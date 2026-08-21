use std::sync::Arc;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

use crate::blok::Blok;
use crate::dompet::Dompet;
use crate::konsensus::MesinKonsensus;
use crate::mempool::Mempool;
use crate::rantai::RantaiBlok;
use crate::status::StatusBukuBesar;
use crate::transaksi::Transaksi;

/// Status bersama (*Shared State*) yang dikelola oleh satu node blockchain NusaChain.
pub struct StatusNode {
    pub rantai: RantaiBlok,
    pub status_buku_besar: StatusBukuBesar,
    pub mempool: Mempool,
}

impl StatusNode {
    pub fn baru() -> Self {
        let mut status_buku_besar = StatusBukuBesar::baru();
        let rantai = RantaiBlok::baru();

        // Terapkan blok genesis ke status buku besar
        let _ = status_buku_besar.terapkan_blok(rantai.blok_terakhir());

        Self {
            rantai,
            status_buku_besar,
            mempool: Mempool::baru(),
        }
    }
}

pub type StatusBersama = Arc<RwLock<StatusNode>>;

/// Respons standar API
#[derive(Serialize)]
pub struct ResponsApi<T> {
    pub sukses: bool,
    pub pesan: String,
    pub data: Option<T>,
}

/// Permintaan penambangan blok
#[derive(Deserialize)]
pub struct PermintaanTambang {
    pub alamat_penambang: String,
}

/// Handler: Mengambil seluruh rangkaian blok
async fn handler_ambil_rantai(State(state): State<StatusBersama>) -> impl IntoResponse {
    let node = state.read().await;
    Json(ResponsApi {
        sukses: true,
        pesan: "Berhasil mengambil seluruh rantai blok".to_string(),
        data: Some(node.rantai.daftar_blok.clone()),
    })
}

/// Handler: Mengambil blok terakhir
async fn handler_ambil_blok_terakhir(State(state): State<StatusBersama>) -> impl IntoResponse {
    let node = state.read().await;
    Json(ResponsApi {
        sukses: true,
        pesan: "Berhasil mengambil blok terakhir".to_string(),
        data: Some(node.rantai.blok_terakhir().clone()),
    })
}

/// Handler: Mengambil saldo dan nonce akun
async fn handler_ambil_saldo(
    State(state): State<StatusBersama>,
    Path(alamat): Path<String>,
) -> impl IntoResponse {
    let node = state.read().await;
    let saldo = node.status_buku_besar.ambil_saldo(&alamat);
    let nonce = node.status_buku_besar.ambil_nonce(&alamat);

    let info_akun = serde_json::json!({
        "alamat": alamat,
        "saldo": saldo,
        "nonce": nonce
    });

    Json(ResponsApi {
        sukses: true,
        pesan: "Berhasil mengambil info akun".to_string(),
        data: Some(info_akun),
    })
}

/// Handler: Mengambil antrean transaksi di mempool
async fn handler_ambil_mempool(State(state): State<StatusBersama>) -> impl IntoResponse {
    let node = state.read().await;
    Json(ResponsApi {
        sukses: true,
        pesan: "Berhasil mengambil antrean mempool".to_string(),
        data: Some(node.mempool.antrean.clone()),
    })
}

/// Handler: Membuat dompet kripto baru
async fn handler_buat_dompet() -> impl IntoResponse {
    let dompet = Dompet::buat_baru();
    Json(ResponsApi {
        sukses: true,
        pesan: "Berhasil menghasilkan dompet baru".to_string(),
        data: Some(dompet),
    })
}

/// Handler: Mengirim transaksi baru ke dalam mempool
async fn handler_kirim_transaksi(
    State(state): State<StatusBersama>,
    Json(transaksi): Json<Transaksi>,
) -> impl IntoResponse {
    let mut node = state.write().await;

    // 1. Validasi transaksi terhadap status buku besar
    if let Err(galat) = node.status_buku_besar.validasi_transaksi(&transaksi) {
        return (
            StatusCode::BAD_REQUEST,
            Json(ResponsApi::<Transaksi> {
                sukses: false,
                pesan: format!("Transaksi ditolak: {}", galat),
                data: None,
            }),
        );
    }

    // 2. Masukkan ke mempool
    if let Err(galat) = node.mempool.tambah_transaksi(transaksi.clone()) {
        return (
            StatusCode::BAD_REQUEST,
            Json(ResponsApi::<Transaksi> {
                sukses: false,
                pesan: format!("Gagal menambahkan ke mempool: {}", galat),
                data: None,
            }),
        );
    }

    (
        StatusCode::OK,
        Json(ResponsApi {
            sukses: true,
            pesan: "Transaksi berhasil diterima ke dalam antrean mempool".to_string(),
            data: Some(transaksi),
        }),
    )
}

/// Handler: Menambang blok baru
async fn handler_tambang(
    State(state): State<StatusBersama>,
    Json(permintaan): Json<PermintaanTambang>,
) -> impl IntoResponse {
    let mut node = state.write().await;

    let blok_sebelumnya = node.rantai.blok_terakhir();
    let indeks_baru = blok_sebelumnya.indeks + 1;
    let hash_sebelumnya = blok_sebelumnya.hash.clone();
    let tingkat_kesulitan = node.rantai.tingkat_kesulitan;

    // Siapkan transaksi: Coinbase + transaksi mempool
    let mut daftar_tx = Vec::new();
    let hadiah_coinbase = node.status_buku_besar.hadiah_blok;
    daftar_tx.push(Transaksi::buat_transaksi_coinbase(
        &permintaan.alamat_penambang,
        hadiah_coinbase,
    ));

    // Ambil transaksi siap dari mempool (maksimal 10 transaksi per blok)
    let tx_mempool = node.mempool.ambil_transaksi_siap(10);
    daftar_tx.extend(tx_mempool);

    let waktu_sekarang = Utc::now().timestamp();

    // Jalankan algoritma Proof of Work
    let blok_baru = MesinKonsensus::tambang_blok(
        indeks_baru,
        hash_sebelumnya,
        daftar_tx,
        tingkat_kesulitan,
        waktu_sekarang,
    );

    // Terapkan ke state ledger
    if let Err(galat) = node.status_buku_besar.terapkan_blok(&blok_baru) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ResponsApi::<Blok> {
                sukses: false,
                pesan: format!("Gagal menerapkan blok: {}", galat),
                data: None,
            }),
        );
    }

    // Masukkan ke rantai
    if let Err(galat) = node.rantai.tambah_blok(blok_baru.clone()) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ResponsApi::<Blok> {
                sukses: false,
                pesan: format!("Gagal menambahkan blok ke rantai: {}", galat),
                data: None,
            }),
        );
    }

    // Bersihkan transaksi yang telah ditambang dari mempool
    let hash_terkonfirmasi: Vec<String> = blok_baru
        .daftar_transaksi
        .iter()
        .map(|t| t.hash.clone())
        .collect();
    node.mempool.hapus_transaksi(&hash_terkonfirmasi);

    (
        StatusCode::OK,
        Json(ResponsApi {
            sukses: true,
            pesan: format!("Blok #{} berhasil ditambang!", blok_baru.indeks),
            data: Some(blok_baru),
        }),
    )
}

/// Membangun rute router Axum untuk server REST API
pub fn bangun_router(state: StatusBersama) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/rantai", get(handler_ambil_rantai))
        .route("/api/blok/terakhir", get(handler_ambil_blok_terakhir))
        .route("/api/saldo/:alamat", get(handler_ambil_saldo))
        .route("/api/mempool", get(handler_ambil_mempool))
        .route("/api/dompet/baru", post(handler_buat_dompet))
        .route("/api/transaksi/kirim", post(handler_kirim_transaksi))
        .route("/api/tambang", post(handler_tambang))
        .nest_service("/", ServeDir::new("static"))
        .layer(cors)
        .with_state(state)
}
