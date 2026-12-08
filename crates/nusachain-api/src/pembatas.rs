//! Pembatas laju permintaan sederhana berbasis *token bucket* per alamat IP.
//!
//! Tujuannya bukan perlindungan DDoS tingkat lanjut, melainkan menjaga agar satu
//! klien tidak dapat membanjiri endpoint mutasi (kirim transaksi, tambang,
//! faucet) dan menghabiskan CPU node. Untuk produksi, pembatasan sebaiknya
//! dilakukan di lapisan *reverse proxy*.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;

/// Jumlah maksimum entri yang dilacak sebelum pembersihan dilakukan.
const BATAS_ENTRI: usize = 8_192;

/// Status satu ember token.
#[derive(Debug, Clone, Copy)]
struct Ember {
    token: f64,
    terakhir: Instant,
}

/// Pembatas laju per alamat IP.
#[derive(Clone)]
pub struct PembatasLaju {
    kapasitas: f64,
    isi_ulang_per_detik: f64,
    ember: Arc<Mutex<HashMap<IpAddr, Ember>>>,
}

impl PembatasLaju {
    /// Membuat pembatas dengan kuota `permintaan_per_menit` per IP.
    pub fn baru(permintaan_per_menit: u32) -> Self {
        let kapasitas = permintaan_per_menit.max(1) as f64;
        Self {
            kapasitas,
            isi_ulang_per_detik: kapasitas / 60.0,
            ember: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Memeriksa apakah satu permintaan dari `ip` boleh dilanjutkan.
    pub fn periksa(&self, ip: IpAddr) -> bool {
        let sekarang = Instant::now();
        let mut ember = match self.ember.lock() {
            Ok(guard) => guard,
            // Bila mutex teracuni, izinkan permintaan agar kegagalan pembatas
            // tidak mematikan seluruh API.
            Err(_) => return true,
        };

        if ember.len() > BATAS_ENTRI {
            // Buang entri yang sudah penuh untuk mencegah pertumbuhan memori.
            ember.retain(|_, e| {
                let berlalu = sekarang.duration_since(e.terakhir).as_secs_f64();
                e.token + berlalu * self.isi_ulang_per_detik < self.kapasitas
            });
        }

        let entri = ember.entry(ip).or_insert(Ember {
            token: self.kapasitas,
            terakhir: sekarang,
        });

        let berlalu = sekarang.duration_since(entri.terakhir).as_secs_f64();
        entri.token = (entri.token + berlalu * self.isi_ulang_per_detik).min(self.kapasitas);
        entri.terakhir = sekarang;

        if entri.token < 1.0 {
            return false;
        }

        entri.token -= 1.0;
        true
    }
}

/// Middleware Axum yang menolak permintaan melebihi kuota.
pub async fn batasi_laju(
    State(pembatas): State<PembatasLaju>,
    permintaan: Request,
    lanjut: Next,
) -> Response {
    let ip = permintaan
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));

    if !pembatas.periksa(ip) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "sukses": false,
                "galat": {
                    "kode": "TERLALU_BANYAK_PERMINTAAN",
                    "pesan": "Kuota permintaan terlampaui. Coba lagi beberapa saat lagi."
                }
            })),
        )
            .into_response();
    }

    lanjut.run(permintaan).await
}

#[cfg(test)]
mod uji_pembatas {
    use super::*;

    #[test]
    fn kuota_menolak_setelah_habis() {
        let pembatas = PembatasLaju::baru(3);
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);

        assert!(pembatas.periksa(ip));
        assert!(pembatas.periksa(ip));
        assert!(pembatas.periksa(ip));
        assert!(!pembatas.periksa(ip), "permintaan keempat harus ditolak");
    }

    #[test]
    fn ip_berbeda_memiliki_ember_sendiri() {
        let pembatas = PembatasLaju::baru(1);
        let ip_a = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
        let ip_b = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2));

        assert!(pembatas.periksa(ip_a));
        assert!(!pembatas.periksa(ip_a));
        assert!(pembatas.periksa(ip_b));
    }
}
