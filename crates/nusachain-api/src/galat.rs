//! Amplop respons dan pemetaan galat ke kode status HTTP.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use nusachain_core::galat::GalatBlockchain;
use nusachain_node::GalatNode;

/// Metadata paginasi.
#[derive(Debug, Clone, Serialize)]
pub struct Meta {
    /// Halaman saat ini (berbasis 1).
    pub halaman: usize,
    /// Jumlah item per halaman.
    pub per_halaman: usize,
    /// Total item yang tersedia.
    pub total: usize,
    /// Total halaman.
    pub total_halaman: usize,
}

impl Meta {
    /// Menghitung metadata paginasi dari total item.
    pub fn baru(halaman: usize, per_halaman: usize, total: usize) -> Self {
        let total_halaman = total.div_ceil(per_halaman.max(1));
        Self {
            halaman,
            per_halaman,
            total,
            total_halaman,
        }
    }
}

/// Detail galat yang dikirim ke klien.
#[derive(Debug, Clone, Serialize)]
pub struct GalatApi {
    /// Kode galat yang stabil dan dapat diperiksa program.
    pub kode: String,
    /// Pesan berbahasa Indonesia yang dapat ditampilkan langsung.
    pub pesan: String,
}

/// Amplop respons standar.
#[derive(Debug, Clone, Serialize)]
pub struct Amplop<T> {
    /// `true` bila permintaan berhasil.
    pub sukses: bool,
    /// Payload, bila ada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    /// Metadata paginasi, bila relevan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    /// Detail galat, bila gagal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub galat: Option<GalatApi>,
}

impl<T> Amplop<T> {
    /// Amplop sukses tanpa metadata.
    pub fn sukses(data: T) -> Self {
        Self {
            sukses: true,
            data: Some(data),
            meta: None,
            galat: None,
        }
    }

    /// Amplop sukses dengan metadata paginasi.
    pub fn sukses_dengan_meta(data: T, meta: Meta) -> Self {
        Self {
            sukses: true,
            data: Some(data),
            meta: Some(meta),
            galat: None,
        }
    }
}

/// Membentuk respons sukses berstatus 200.
pub fn sukses<T: Serialize>(data: T) -> Response {
    (StatusCode::OK, Json(Amplop::sukses(data))).into_response()
}

/// Membentuk respons sukses berstatus 200 dengan metadata paginasi.
pub fn sukses_halaman<T: Serialize>(data: T, meta: Meta) -> Response {
    (StatusCode::OK, Json(Amplop::sukses_dengan_meta(data, meta))).into_response()
}

/// Membentuk respons galat dari galat node.
pub fn gagal(galat: GalatNode) -> Response {
    let (status, kode) = petakan(&galat);
    let badan: Amplop<()> = Amplop {
        sukses: false,
        data: None,
        meta: None,
        galat: Some(GalatApi {
            kode: kode.to_string(),
            pesan: galat.to_string(),
        }),
    };
    (status, Json(badan)).into_response()
}

/// Memetakan galat domain ke kode status HTTP dan kode galat API.
fn petakan(galat: &GalatNode) -> (StatusCode, &'static str) {
    match galat {
        GalatNode::Domain(domain) => petakan_domain(domain),
        GalatNode::Penyimpanan(_) => (StatusCode::INTERNAL_SERVER_ERROR, "GALAT_PENYIMPANAN"),
        GalatNode::PenambanganDibatalkan => (StatusCode::CONFLICT, "PENAMBANGAN_DIBATALKAN"),
        GalatNode::SedangMenambang => (StatusCode::CONFLICT, "SEDANG_MENAMBANG"),
        GalatNode::AlamatTidakValid(_) => (StatusCode::BAD_REQUEST, "ALAMAT_TIDAK_VALID"),
        GalatNode::FaucetNonaktif => (StatusCode::FORBIDDEN, "FAUCET_NONAKTIF"),
        GalatNode::FaucetTerlaluSering { .. } => {
            (StatusCode::TOO_MANY_REQUESTS, "FAUCET_TERLALU_SERING")
        }
        GalatNode::TidakDitemukan(_) => (StatusCode::NOT_FOUND, "TIDAK_DITEMUKAN"),
        GalatNode::PermintaanTidakValid(_) => (StatusCode::BAD_REQUEST, "PERMINTAAN_TIDAK_VALID"),
    }
}

/// Memetakan galat domain ke kode status HTTP.
fn petakan_domain(galat: &GalatBlockchain) -> (StatusCode, &'static str) {
    match galat {
        GalatBlockchain::SaldoTidakCukup { .. } => {
            (StatusCode::UNPROCESSABLE_ENTITY, "SALDO_TIDAK_CUKUP")
        }
        GalatBlockchain::NonceTidakSesuai { .. } => {
            (StatusCode::UNPROCESSABLE_ENTITY, "NONCE_TIDAK_SESUAI")
        }
        GalatBlockchain::NonceTidakBerurutan { .. } => {
            (StatusCode::UNPROCESSABLE_ENTITY, "NONCE_TIDAK_BERURUTAN")
        }
        GalatBlockchain::TandaTanganTidakSah { .. } => {
            (StatusCode::UNPROCESSABLE_ENTITY, "TANDA_TANGAN_TIDAK_SAH")
        }
        GalatBlockchain::TransaksiTidakSah { .. } => {
            (StatusCode::BAD_REQUEST, "TRANSAKSI_TIDAK_SAH")
        }
        GalatBlockchain::FormatKunciTidakValid { .. } => {
            (StatusCode::BAD_REQUEST, "FORMAT_KUNCI_TIDAK_VALID")
        }
        GalatBlockchain::BiayaTerlaluRendah { .. } => {
            (StatusCode::UNPROCESSABLE_ENTITY, "BIAYA_TERLALU_RENDAH")
        }
        GalatBlockchain::TransaksiSudahAda { .. } => (StatusCode::CONFLICT, "TRANSAKSI_SUDAH_ADA"),
        GalatBlockchain::MempoolPenuh { .. } => (StatusCode::TOO_MANY_REQUESTS, "MEMPOOL_PENUH"),
        GalatBlockchain::EncodingTidakValid { .. } => (StatusCode::BAD_REQUEST, "DATA_TIDAK_VALID"),
        _ => (StatusCode::CONFLICT, "KONSENSUS_DITOLAK"),
    }
}
