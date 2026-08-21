use serde::{Deserialize, Serialize};
use crate::galat::GalatBlockchain;
use crate::transaksi::Transaksi;

/// Pengelola antrean transaksi yang belum terkonfirmasi ke dalam blok (Mempool).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Mempool {
    /// Daftar transaksi yang menunggu untuk ditambang
    pub antrean: Vec<Transaksi>,
}

impl Mempool {
    /// Membuat antrean mempool baru yang kosong.
    pub fn baru() -> Self {
        Self {
            antrean: Vec::new(),
        }
    }

    /// Menambahkan transaksi baru ke dalam mempool.
    pub fn tambah_transaksi(&mut self, transaksi: Transaksi) -> Result<(), GalatBlockchain> {
        // Cek duplikasi transaksi dalam antrean
        if self.antrean.iter().any(|tx| tx.hash == transaksi.hash) {
            return Err(GalatBlockchain::TransaksiSudahAda {
                hash_transaksi: transaksi.hash,
            });
        }

        self.antrean.push(transaksi);
        Ok(())
    }

    /// Mengambil sejumlah transaksi dari antrean untuk dibungkus ke dalam blok baru.
    pub fn ambil_transaksi_siap(&self, batas_maksimum: usize) -> Vec<Transaksi> {
        self.antrean.iter().take(batas_maksimum).cloned().collect()
    }

    /// Menghapus transaksi yang telah berhasil dimasukkan ke dalam blok dari antrean mempool.
    pub fn hapus_transaksi(&mut self, daftar_hash_terkonfirmasi: &[String]) {
        self.antrean.retain(|tx| !daftar_hash_terkonfirmasi.contains(&tx.hash));
    }

    /// Menghitung jumlah transaksi yang saat ini mengantre.
    pub fn jumlah_antrean(&self) -> usize {
        self.antrean.len()
    }
}

#[cfg(test)]
mod uji_mempool {
    use super::*;

    #[test]
    fn uji_tambah_dan_ambil_mempool() {
        let mut mempool = Mempool::baru();
        let tx1 = Transaksi::buat_transaksi_baru("a".into(), "b".into(), 10, 1, 1);
        let tx2 = Transaksi::buat_transaksi_baru("c".into(), "d".into(), 20, 1, 1);

        assert!(mempool.tambah_transaksi(tx1.clone()).is_ok());
        assert!(mempool.tambah_transaksi(tx2.clone()).is_ok());
        assert_eq!(mempool.jumlah_antrean(), 2);

        // Duplikasi harus gagal
        assert!(mempool.tambah_transaksi(tx1.clone()).is_err());

        // Ambil transaksi
        let siap = mempool.ambil_transaksi_siap(1);
        assert_eq!(siap.len(), 1);

        // Hapus transaksi terkonfirmasi
        mempool.hapus_transaksi(&[tx1.hash]);
        assert_eq!(mempool.jumlah_antrean(), 1);
    }
}
