//! Endpoint WebSocket realtime.
//!
//! Klien berlangganan di `/api/v1/ws` dan menerima peristiwa node sebagai JSON.
//! Karakteristik yang dijaga:
//!
//! * **Heartbeat** — ping dikirim setiap 25 detik saat tidak ada aktivitas agar
//!   koneksi tidak diputus oleh proxy perantara.
//! * **Backpressure** — bila klien tertinggal, node mengirim pemberitahuan
//!   `tertinggal` alih-alih menumpuk pesan di memori tanpa batas.
//! * **Batas koneksi** — jumlah koneksi bersamaan dibatasi agar satu klien tidak
//!   dapat menghabiskan slot.
//! * **Pembersihan** — slot koneksi selalu dikembalikan, termasuk saat galat.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use tokio::sync::broadcast::error::RecvError;

use nusachain_node::runtime::StatusBersama;

/// Jumlah maksimum koneksi WebSocket bersamaan.
pub const BATAS_KONEKSI: usize = 256;

/// Status yang dibagikan ke handler WebSocket.
#[derive(Clone)]
pub struct StatusRealtime {
    /// Status node.
    pub node: StatusBersama,
    /// Jumlah koneksi aktif saat ini.
    pub koneksi_aktif: Arc<AtomicUsize>,
}

impl StatusRealtime {
    /// Membuat status realtime baru.
    pub fn baru(node: StatusBersama) -> Self {
        Self {
            node,
            koneksi_aktif: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Jumlah koneksi aktif.
    pub fn jumlah_aktif(&self) -> usize {
        self.koneksi_aktif.load(Ordering::Relaxed)
    }
}

/// Handler upgrade WebSocket.
pub async fn handler_ws(
    upgrade: WebSocketUpgrade,
    State(status): State<StatusRealtime>,
) -> Response {
    let jumlah = status.koneksi_aktif.fetch_add(1, Ordering::SeqCst);

    if jumlah >= BATAS_KONEKSI {
        status.koneksi_aktif.fetch_sub(1, Ordering::SeqCst);
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "Batas koneksi realtime tercapai. Coba lagi nanti.",
        )
            .into_response();
    }

    let status_untuk_soket = status.clone();
    upgrade.on_upgrade(move |soket| async move {
        tangani_soket(soket, status_untuk_soket).await;
    })
}

/// Mengelola satu koneksi WebSocket hingga ditutup.
async fn tangani_soket(mut soket: WebSocket, status: StatusRealtime) {
    let mut langganan = {
        let node = status.node.read().await;
        node.berlangganan()
    };

    // Sapaan awal: kirim ringkasan agar klien langsung punya konteks.
    let sapaan = {
        let node = status.node.read().await;
        serde_json::json!({
            "jenis": "terhubung",
            "jaringan": node.konfigurasi().id_jaringan,
            "tinggi": node.rantai().tinggi(),
            "transaksi_tertunda": node.mempool().jumlah(),
        })
        .to_string()
    };

    if soket.send(Message::Text(sapaan)).await.is_err() {
        status.koneksi_aktif.fetch_sub(1, Ordering::SeqCst);
        return;
    }

    let jeda_denyut = Duration::from_secs(25);

    loop {
        tokio::select! {
            peristiwa = langganan.recv() => {
                match peristiwa {
                    Ok(peristiwa) => {
                        let teks = match serde_json::to_string(&peristiwa) {
                            Ok(teks) => teks,
                            Err(_) => continue,
                        };
                        if soket.send(Message::Text(teks)).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(jumlah)) => {
                        // Klien tertinggal: beri tahu, jangan menumpuk antrean.
                        let pesan = serde_json::json!({
                            "jenis": "tertinggal",
                            "jumlah_peristiwa": jumlah,
                        })
                        .to_string();
                        if soket.send(Message::Text(pesan)).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Closed) => break,
                }
            }

            masuk = soket.recv() => {
                match masuk {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Text(teks))) => {
                        if teks.trim() == "ping"
                            && soket
                                .send(Message::Text("{\"jenis\":\"pong\"}".to_string()))
                                .await
                                .is_err()
                        {
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }

            _ = tokio::time::sleep(jeda_denyut) => {
                if soket.send(Message::Ping(Vec::new())).await.is_err() {
                    break;
                }
            }
        }
    }

    status.koneksi_aktif.fetch_sub(1, Ordering::SeqCst);
}
