//! Inti domain NusaChain.
//!
//! Crate ini sengaja tidak bergantung pada runtime jaringan, basis data, maupun
//! lapisan HTTP. Seluruh aturan konsensus, struktur data blok/transaksi,
//! kriptografi, dan mesin status buku besar berada di sini agar dapat diuji
//! secara deterministik tanpa menyalakan server.
//!
//! # Peta modul
//!
//! | Modul | Tanggung jawab |
//! | --- | --- |
//! | [`konstanta`] | Parameter protokol yang berlaku global |
//! | [`galat`] | Tipe galat terstruktur |
//! | [`kripto`] | SHA-256, akar Merkle, bukti inklusi |
//! | [`encoding`] | Format biner kanonikal (versioned) untuk hashing |
//! | [`transaksi`] | Model transaksi dan aturan bentuknya |
//! | [`blok`] | Header, blok, dan komitmen transaksi |
//! | [`konsensus`] | Mesin Proof-of-Work yang dapat dibatalkan |
//! | [`rantai`] | Rantai blok, validasi struktur, dan retarget kesulitan |
//! | [`status`] | Buku besar berbasis akun (saldo + nonce) |
//! | [`mempool`] | Antrean transaksi dengan kebijakan biaya |
//! | [`dompet`] | Pasangan kunci Ed25519 dan verifikasi tanda tangan |

pub mod blok;
pub mod dompet;
pub mod encoding;
pub mod galat;
pub mod konsensus;
pub mod konstanta;
pub mod kripto;
pub mod mempool;
pub mod rantai;
pub mod status;
pub mod transaksi;

pub use blok::Blok;
pub use dompet::Dompet;
pub use galat::GalatBlockchain;
pub use rantai::RantaiBlok;
pub use status::{Akun, StatusBukuBesar};
pub use transaksi::{JenisTransaksi, Transaksi};
