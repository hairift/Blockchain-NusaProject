//! REST API dan WebSocket realtime NusaChain.
//!
//! Lapisan ini hanya berisi penerjemahan HTTP: memvalidasi parameter,
//! memanggil [`nusachain_node::RuntimeNode`], lalu membentuk respons. Tidak ada
//! aturan konsensus di sini, sehingga API dapat diganti tanpa menyentuh inti.
//!
//! # Bentuk respons
//!
//! Seluruh endpoint memakai amplop yang konsisten:
//!
//! ```json
//! { "sukses": true, "data": { }, "meta": { } }
//! ```
//!
//! ```json
//! { "sukses": false, "galat": { "kode": "TIDAK_DITEMUKAN", "pesan": "..." } }
//! ```

pub mod dto;
pub mod galat;
pub mod pembatas;
pub mod rute;
pub mod statis;
pub mod ws;

pub use galat::{Amplop, GalatApi};
pub use rute::bangun_router;
