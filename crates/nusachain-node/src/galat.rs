//! Galat tingkat node.
//!
//! Galat domain dari `nusachain-core` dan galat penyimpanan dibungkus di sini
//! agar lapisan API cukup menangani satu tipe galat dan memetakannya ke kode
//! status HTTP.

use thiserror::Error;

use nusachain_core::galat::GalatBlockchain;
use nusachain_storage::GalatPenyimpanan;

/// Galat yang dapat muncul dari operasi node.
#[derive(Debug, Error)]
pub enum GalatNode {
    /// Pelanggaran aturan domain (konsensus, transaksi, buku besar).
    #[error("{0}")]
    Domain(#[from] GalatBlockchain),

    /// Kegagalan penyimpanan persisten.
    #[error("{0}")]
    Penyimpanan(#[from] GalatPenyimpanan),

    /// Penambangan dibatalkan sebelum nonce ditemukan.
    #[error("penambangan dibatalkan")]
    PenambanganDibatalkan,

    /// Sudah ada proses penambangan yang berjalan.
    #[error("proses penambangan lain sedang berjalan")]
    SedangMenambang,

    /// Alamat penambang tidak valid.
    #[error("alamat penambang tidak valid: {0}")]
    AlamatTidakValid(String),

    /// Faucet dinonaktifkan pada konfigurasi node.
    #[error("faucet dinonaktifkan pada node ini")]
    FaucetNonaktif,

    /// Permintaan faucet dilakukan terlalu sering.
    #[error("faucet untuk alamat ini baru saja diklaim, tunggu {sisa_detik} detik lagi")]
    FaucetTerlaluSering { sisa_detik: i64 },

    /// Sumber daya yang diminta tidak ditemukan.
    #[error("{0}")]
    TidakDitemukan(String),

    /// Permintaan tidak sah dari sisi pemanggil.
    #[error("{0}")]
    PermintaanTidakValid(String),
}
