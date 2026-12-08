//! Bus peristiwa realtime.
//!
//! Node menerbitkan peristiwa setiap kali ada perubahan yang menarik bagi klien
//! (blok baru, transaksi masuk, status penambangan). Lapisan API meneruskannya
//! ke WebSocket. Penerbitan bersifat *best effort*: bila tidak ada pelanggan,
//! peristiwa dibuang tanpa memblokir operasi node.

use serde::Serialize;

use nusachain_core::blok::Blok;
use nusachain_core::transaksi::Transaksi;

/// Peristiwa yang diterbitkan node.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "jenis", rename_all = "snake_case")]
pub enum Peristiwa {
    /// Blok baru berhasil ditambahkan ke rantai.
    BlokBaru {
        /// Blok yang baru dikomit.
        blok: Blok,
    },

    /// Transaksi baru diterima ke dalam mempool.
    TransaksiBaru {
        /// Transaksi yang diterima.
        transaksi: Transaksi,
    },

    /// Transaksi yang sebelumnya di mempool kini masuk blok.
    TransaksiTerkonfirmasi {
        /// Hash transaksi.
        hash: String,
        /// Ketinggian blok yang memuatnya.
        blok: u64,
    },

    /// Perubahan status penambangan.
    StatusPenambangan {
        /// `true` bila proses tambang sedang berjalan.
        sedang_menambang: bool,
        /// `true` bila penambang otomatis aktif.
        otomatis: bool,
    },

    /// Ringkasan statistik jaringan setelah perubahan.
    StatistikJaringan {
        /// Ketinggian rantai.
        tinggi: u64,
        /// Jumlah transaksi menunggu.
        transaksi_tertunda: usize,
        /// Tingkat kesulitan saat ini.
        kesulitan: u32,
    },
}
