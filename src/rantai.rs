use serde::{Deserialize, Serialize};
use crate::blok::Blok;
use crate::galat::GalatBlockchain;
use crate::konsensus::MesinKonsensus;

/// Pengelola struktur data Rantai Blok (Blockchain Ledger)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RantaiBlok {
    /// Rangkaian blok yang saling terhubung secara berurutan
    pub daftar_blok: Vec<Blok>,
    /// Tingkat kesulitan penambangan Proof-of-Work saat ini
    pub tingkat_kesulitan: u32,
}

impl Default for RantaiBlok {
    fn default() -> Self {
        Self::baru()
    }
}

impl RantaiBlok {
    /// Menginisialisasi rantai blockchain baru dengan Blok Genesis otomatis.
    pub fn baru() -> Self {
        let blok_genesis = Blok::buat_blok_genesis();
        Self {
            daftar_blok: vec![blok_genesis],
            tingkat_kesulitan: 2,
        }
    }

    /// Mengambil referensi ke blok paling ujung/terakhir (pucuk rantai).
    pub fn blok_terakhir(&self) -> &Blok {
        self.daftar_blok
            .last()
            .expect("Rantai blok tidak boleh kosong setelah Genesis")
    }

    /// Menambahkan blok baru ke dalam rantai setelah divalidasi keabsahannya.
    pub fn tambah_blok(&mut self, blok: Blok) -> Result<(), GalatBlockchain> {
        let blok_sebelumnya = self.blok_terakhir();

        // 1. Verifikasi indeks berurutan
        if blok.indeks != blok_sebelumnya.indeks + 1 {
            return Err(GalatBlockchain::IndeksTidakBerurutan {
                diharapkan: blok_sebelumnya.indeks + 1,
                ditemukan: blok.indeks,
            });
        }

        // 2. Verifikasi keterikatan hash sebelumnya
        if blok.hash_sebelumnya != blok_sebelumnya.hash {
            return Err(GalatBlockchain::HashSebelumnyaTidakCocok {
                indeks: blok.indeks,
                diharapkan: blok_sebelumnya.hash.clone(),
                ditemukan: blok.hash_sebelumnya,
            });
        }

        // 3. Verifikasi Proof of Work
        if !MesinKonsensus::verifikasi_bukti_kerja(&blok) {
            return Err(GalatBlockchain::BuktiKerjaTidakValid {
                tingkat_kesulitan: blok.tingkat_kesulitan,
            });
        }

        self.daftar_blok.push(blok);
        Ok(())
    }

    /// Memvalidasi integritas matematis seluruh rantai blok dari Genesis hingga pucuk.
    pub fn validasi_integritas(&self) -> Result<(), GalatBlockchain> {
        if self.daftar_blok.is_empty() {
            return Ok(());
        }

        // Verifikasi Blok Genesis
        let genesis = &self.daftar_blok[0];
        if genesis.indeks != 0 || genesis.hash != genesis.hitung_ulang_hash() {
            return Err(GalatBlockchain::HashTidakValid {
                diharapkan: genesis.hitung_ulang_hash(),
                ditemukan: genesis.hash.clone(),
            });
        }

        // Verifikasi setiap blok berikutnya
        for i in 1..self.daftar_blok.len() {
            let blok_sekarang = &self.daftar_blok[i];
            let blok_sebelumnya = &self.daftar_blok[i - 1];

            if blok_sekarang.indeks != blok_sebelumnya.indeks + 1 {
                return Err(GalatBlockchain::IndeksTidakBerurutan {
                    diharapkan: blok_sebelumnya.indeks + 1,
                    ditemukan: blok_sekarang.indeks,
                });
            }

            if blok_sekarang.hash_sebelumnya != blok_sebelumnya.hash {
                return Err(GalatBlockchain::HashSebelumnyaTidakCocok {
                    indeks: blok_sekarang.indeks,
                    diharapkan: blok_sebelumnya.hash.clone(),
                    ditemukan: blok_sekarang.hash_sebelumnya.clone(),
                });
            }

            if blok_sekarang.hash != blok_sekarang.hitung_ulang_hash() {
                return Err(GalatBlockchain::HashTidakValid {
                    diharapkan: blok_sekarang.hitung_ulang_hash(),
                    ditemukan: blok_sekarang.hash.clone(),
                });
            }

            if !MesinKonsensus::verifikasi_bukti_kerja(blok_sekarang) {
                return Err(GalatBlockchain::BuktiKerjaTidakValid {
                    tingkat_kesulitan: blok_sekarang.tingkat_kesulitan,
                });
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod uji_rantai {
    use super::*;

    #[test]
    fn uji_inisialisasi_dan_validasi_rantai() {
        let rantai = RantaiBlok::baru();
        assert_eq!(rantai.daftar_blok.len(), 1);
        assert!(rantai.validasi_integritas().is_ok());
    }

    #[test]
    fn uji_tambah_blok_valid() {
        let mut rantai = RantaiBlok::baru();
        let blok_baru = MesinKonsensus::tambang_blok(
            1,
            rantai.blok_terakhir().hash.clone(),
            vec![],
            rantai.tingkat_kesulitan,
            1700000005,
        );

        assert!(rantai.tambah_blok(blok_baru).is_ok());
        assert_eq!(rantai.daftar_blok.len(), 2);
        assert!(rantai.validasi_integritas().is_ok());
    }

    #[test]
    fn uji_deteksi_manipulasi_rantai() {
        let mut rantai = RantaiBlok::baru();
        let blok_baru = MesinKonsensus::tambang_blok(
            1,
            rantai.blok_terakhir().hash.clone(),
            vec![],
            rantai.tingkat_kesulitan,
            1700000005,
        );
        assert!(rantai.tambah_blok(blok_baru).is_ok());

        // Manipulasi data blok genesis
        rantai.daftar_blok[0].hash = "manipulasi_hacker".to_string();

        assert!(rantai.validasi_integritas().is_err());
    }
}
