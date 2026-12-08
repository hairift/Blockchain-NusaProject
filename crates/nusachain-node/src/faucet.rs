//! Faucet testnet.
//!
//! Faucet membagikan koin uji coba melalui transaksi penerbitan bertanda
//! [`nusachain_core::transaksi::JenisTransaksi::Faucet`]. Transaksi ini tidak
//! membutuhkan kunci privat, sehingga node tidak perlu menyimpan rahasia apa pun
//! untuk menjalankannya.
//!
//! # Batasan yang harus dipahami
//!
//! Penerbitan faucet **menambah total suplai koin**. Ini disengaja: koin testnet
//! tidak memiliki nilai ekonomi, dan mekanisme ini setara dengan faucet pada
//! jaringan uji publik. Untuk jaringan bernilai nyata, penerbitan seperti ini
//! harus dihapus atau diganti alokasi genesis yang tetap.
//!
//! Pembatasan dilakukan per alamat dengan jeda waktu, disimpan di memori
//! sehingga hitungannya kembali ke nol setelah node dijalankan ulang.

use std::collections::HashMap;

use nusachain_core::konstanta::{JEDA_FAUCET_DETIK, JUMLAH_FAUCET};

use crate::galat::GalatNode;

/// Layanan faucet testnet.
#[derive(Debug, Clone)]
pub struct Faucet {
    aktif: bool,
    jumlah: u64,
    jeda_detik: i64,
    klaim_terakhir: HashMap<String, i64>,
}

impl Faucet {
    /// Membuat layanan faucet.
    pub fn baru(aktif: bool) -> Self {
        Self {
            aktif,
            jumlah: JUMLAH_FAUCET,
            jeda_detik: JEDA_FAUCET_DETIK,
            klaim_terakhir: HashMap::new(),
        }
    }

    /// `true` bila faucet diaktifkan pada node ini.
    pub fn aktif(&self) -> bool {
        self.aktif
    }

    /// Jumlah koin yang dibagikan per klaim, dalam satuan terkecil.
    pub fn jumlah(&self) -> u64 {
        self.jumlah
    }

    /// Jeda minimum antar klaim untuk satu alamat, dalam detik.
    pub fn jeda_detik(&self) -> i64 {
        self.jeda_detik
    }

    /// Memeriksa apakah sebuah alamat boleh mengklaim sekarang.
    pub fn periksa(&self, alamat: &str, sekarang: i64) -> Result<(), GalatNode> {
        if !self.aktif {
            return Err(GalatNode::FaucetNonaktif);
        }

        if let Some(waktu_lalu) = self.klaim_terakhir.get(alamat) {
            let berlalu = sekarang - waktu_lalu;
            if berlalu < self.jeda_detik {
                return Err(GalatNode::FaucetTerlaluSering {
                    sisa_detik: self.jeda_detik - berlalu,
                });
            }
        }

        Ok(())
    }

    /// Mencatat bahwa sebuah alamat baru saja mengklaim.
    pub fn catat_klaim(&mut self, alamat: &str, sekarang: i64) {
        self.klaim_terakhir.insert(alamat.to_string(), sekarang);
    }

    /// Jumlah alamat unik yang pernah mengklaim.
    pub fn jumlah_pengklaim(&self) -> usize {
        self.klaim_terakhir.len()
    }
}

#[cfg(test)]
mod uji_faucet {
    use super::*;

    #[test]
    fn faucet_nonaktif_menolak() {
        let faucet = Faucet::baru(false);
        assert!(matches!(
            faucet.periksa("a", 1_000),
            Err(GalatNode::FaucetNonaktif)
        ));
    }

    #[test]
    fn klaim_pertama_diterima() {
        let faucet = Faucet::baru(true);
        assert!(faucet.periksa("a", 1_000).is_ok());
    }

    #[test]
    fn klaim_berulang_ditolak_sampai_jeda_lewat() {
        let mut faucet = Faucet::baru(true);
        faucet.catat_klaim("a", 1_000);

        assert!(matches!(
            faucet.periksa("a", 1_010),
            Err(GalatNode::FaucetTerlaluSering { .. })
        ));
        assert!(faucet.periksa("a", 1_000 + JEDA_FAUCET_DETIK).is_ok());
    }

    #[test]
    fn alamat_berbeda_tidak_saling_memblokir() {
        let mut faucet = Faucet::baru(true);
        faucet.catat_klaim("a", 1_000);
        assert!(faucet.periksa("b", 1_001).is_ok());
    }
}
