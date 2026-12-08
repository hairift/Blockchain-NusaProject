//! Runtime node NusaChain.
//!
//! Crate ini menyatukan seluruh bagian menjadi satu node yang dapat dijalankan:
//! rantai blok, buku besar, mempool, penyimpanan persisten, bus peristiwa
//! realtime, layanan penambangan, dan faucet testnet.
//!
//! Lapisan HTTP sengaja tidak berada di sini. `nusachain-api` hanya memanggil
//! [`runtime::RuntimeNode`], sehingga aturan domain tetap dapat diuji tanpa
//! menyalakan server.

pub mod faucet;
pub mod galat;
pub mod konfigurasi;
pub mod penambang;
pub mod peristiwa;
pub mod runtime;

pub use galat::GalatNode;
pub use konfigurasi::KonfigurasiNode;
pub use peristiwa::Peristiwa;
pub use runtime::{RuntimeNode, StatusBersama};

/// Stempel waktu Unix saat ini dalam detik.
pub fn waktu_unix_sekarang() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|durasi| durasi.as_secs() as i64)
        .unwrap_or(0)
}
