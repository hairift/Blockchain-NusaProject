use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::blok::Blok;
use crate::dompet::verifikasi_tanda_tangan_transaksi;
use crate::galat::GalatBlockchain;
use crate::transaksi::Transaksi;

/// Data rekening/akun dalam buku besar
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Akun {
    /// Saldo koin Nusa yang dimiliki akun
    pub saldo: u64,
    /// Nonce terakhir dari transaksi keluar yang sukses
    pub nonce_terakhir: u64,
}

/// Mesin status buku besar (*Ledger State*) yang mencatat seluruh saldo akun
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusBukuBesar {
    /// Peta pemetaan Alamat -> Akun
    pub buku_besar: HashMap<String, Akun>,
    /// Besaran hadiah koin untuk penambang per blok (default 50 Nusa)
    pub hadiah_blok: u64,
}

impl Default for StatusBukuBesar {
    fn default() -> Self {
        Self::baru()
    }
}

impl StatusBukuBesar {
    /// Membuat instance status buku besar baru
    pub fn baru() -> Self {
        Self {
            buku_besar: HashMap::new(),
            hadiah_blok: 50,
        }
    }

    /// Mengambil saldo dari sebuah alamat dompet (mengembalikan 0 jika alamat belum terdaftar)
    pub fn ambil_saldo(&self, alamat: &str) -> u64 {
        self.buku_besar
            .get(alamat)
            .map(|a| a.saldo)
            .unwrap_or(0)
    }

    /// Mengambil nonce terakhir dari sebuah alamat dompet
    pub fn ambil_nonce(&self, alamat: &str) -> u64 {
        self.buku_besar
            .get(alamat)
            .map(|a| a.nonce_terakhir)
            .unwrap_or(0)
    }

    /// Memvalidasi satu transaksi terhadap status buku besar saat ini.
    pub fn validasi_transaksi(&self, transaksi: &Transaksi) -> Result<(), GalatBlockchain> {
        // 1. Validasi transaksi Coinbase
        if transaksi.apakah_coinbase() {
            return Ok(());
        }

        // 2. Verifikasi tanda tangan digital Ed25519
        let tanda_tangan_sah = verifikasi_tanda_tangan_transaksi(transaksi)?;
        if !tanda_tangan_sah {
            return Err(GalatBlockchain::TandaTanganTidakSah {
                hash_transaksi: transaksi.hash.clone(),
            });
        }

        // 3. Verifikasi Nonce Akun
        let nonce_sekarang = self.ambil_nonce(&transaksi.pengirim);
        let nonce_diharapkan = nonce_sekarang + 1;
        if transaksi.nonce != nonce_diharapkan {
            return Err(GalatBlockchain::NonceTidakSesuai {
                pengirim: transaksi.pengirim.clone(),
                diharapkan: nonce_diharapkan,
                ditemukan: transaksi.nonce,
            });
        }

        // 4. Verifikasi Saldo Cukup
        let total_dibutuhkan = transaksi.jumlah.saturating_add(transaksi.biaya_transaksi);
        let saldo_pengirim = self.ambil_saldo(&transaksi.pengirim);

        if saldo_pengirim < total_dibutuhkan {
            return Err(GalatBlockchain::SaldoTidakCukup {
                alamat: transaksi.pengirim.clone(),
                saldo: saldo_pengirim,
                dibutuhkan: total_dibutuhkan,
            });
        }

        Ok(())
    }

    /// Menerapkan efek satu transaksi ke dalam status buku besar (mutasi saldo).
    pub fn terapkan_transaksi(&mut self, transaksi: &Transaksi) -> Result<(), GalatBlockchain> {
        if transaksi.apakah_coinbase() {
            let akun_penerima = self.buku_besar.entry(transaksi.penerima.clone()).or_insert(Akun {
                saldo: 0,
                nonce_terakhir: 0,
            });
            akun_penerima.saldo = akun_penerima.saldo.saturating_add(transaksi.jumlah);
            return Ok(());
        }

        // Validasi aturan transaksi
        self.validasi_transaksi(transaksi)?;

        let total_keluar = transaksi.jumlah.saturating_add(transaksi.biaya_transaksi);

        // Kurangi saldo dan perbarui nonce pengirim
        if let Some(pengirim) = self.buku_besar.get_mut(&transaksi.pengirim) {
            pengirim.saldo = pengirim.saldo.saturating_sub(total_keluar);
            pengirim.nonce_terakhir = transaksi.nonce;
        }

        // Tambah saldo penerima
        let penerima = self.buku_besar.entry(transaksi.penerima.clone()).or_insert(Akun {
            saldo: 0,
            nonce_terakhir: 0,
        });
        penerima.saldo = penerima.saldo.saturating_add(transaksi.jumlah);

        Ok(())
    }

    /// Menerapkan seluruh transaksi dalam sebuah blok ke status buku besar.
    pub fn terapkan_blok(&mut self, blok: &Blok) -> Result<(), GalatBlockchain> {
        let mut jumlah_coinbase = 0;

        // Salinan sementara untuk rollback otomatis jika salah satu transaksi gagal
        let mut status_sementara = self.clone();

        for tx in &blok.daftar_transaksi {
            if tx.apakah_coinbase() {
                jumlah_coinbase += 1;
                if jumlah_coinbase > 1 {
                    return Err(GalatBlockchain::CoinbaseTidakSah {
                        indeks: blok.indeks,
                    });
                }
            }

            status_sementara.terapkan_transaksi(tx)?;
        }

        // Komit status setelah seluruh transaksi sukses
        *self = status_sementara;
        Ok(())
    }
}

#[cfg(test)]
mod uji_status {
    use super::*;
    use crate::dompet::Dompet;

    #[test]
    fn uji_coinbase_dan_transfer() {
        let mut status = StatusBukuBesar::baru();
        let dompet_alice = Dompet::buat_baru();
        let dompet_bob = Dompet::buat_baru();

        // 1. Berikan hadiah mining ke Alice via Coinbase
        let cb = Transaksi::buat_transaksi_coinbase(&dompet_alice.alamat_hex, 100);
        assert!(status.terapkan_transaksi(&cb).is_ok());
        assert_eq!(status.ambil_saldo(&dompet_alice.alamat_hex), 100);

        // 2. Alice transfer ke Bob 40 Nusa (biaya 2)
        let mut tx = Transaksi::buat_transaksi_baru(
            dompet_alice.alamat_hex.clone(),
            dompet_bob.alamat_hex.clone(),
            40,
            2,
            1,
        );
        assert!(dompet_alice.tanda_tangani_transaksi(&mut tx).is_ok());

        assert!(status.terapkan_transaksi(&tx).is_ok());
        assert_eq!(status.ambil_saldo(&dompet_alice.alamat_hex), 58); // 100 - (40 + 2)
        assert_eq!(status.ambil_saldo(&dompet_bob.alamat_hex), 40);
        assert_eq!(status.ambil_nonce(&dompet_alice.alamat_hex), 1);
    }
}
