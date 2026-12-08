//! Rantai blok: urutan blok, validasi struktur, dan penyesuaian kesulitan.
//!
//! # Aturan yang ditegakkan
//!
//! Setiap blok baru harus lolos seluruh pemeriksaan berikut sebelum diterima:
//!
//! 1. Indeks tepat satu lebih tinggi dari pucuk rantai.
//! 2. `hash_sebelumnya` menunjuk ke hash pucuk.
//! 3. Stempel waktu lebih besar dari pucuk dan tidak melewati toleransi masa depan.
//! 4. Tingkat kesulitan sama dengan hasil algoritma retarget.
//! 5. Hash header cocok dengan hasil perhitungan ulang.
//! 6. Hash memenuhi target kesulitan.
//! 7. `akar_transaksi` cocok dengan akar Merkle dari transaksi yang dibawa.
//! 8. Setiap transaksi memiliki hash yang konsisten dan bentuk yang sah.
//! 9. Paling banyak satu transaksi hadiah, dan bila ada harus di posisi pertama.
//! 10. Hadiah tidak melebihi `hadiah_pada_tinggi + total biaya` blok tersebut.
//!
//! Pemeriksaan saldo dan nonce akun **tidak** dilakukan di sini karena
//! membutuhkan buku besar; itu tugas [`crate::status::StatusBukuBesar`].

use serde::{Deserialize, Serialize};

use crate::blok::Blok;
use crate::galat::GalatBlockchain;
use crate::konsensus::MesinKonsensus;
use crate::konstanta::{
    hadiah_pada_tinggi, BATAS_TRANSAKSI_PER_BLOK, JARAK_RETARGET, KESULITAN_MAKSIMUM,
    KESULITAN_MINIMUM, TOLERANSI_WAKTU_MASA_DEPAN_DETIK, WAKTU_BLOK_TARGET_DETIK,
};
use crate::transaksi::JenisTransaksi;

/// Rantai blok NusaChain.
///
/// Invarian penting: `daftar_blok` tidak pernah kosong karena selalu dimulai
/// dari blok genesis, dan tidak ada operasi yang menghapus blok dari tengah.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RantaiBlok {
    /// Blok-blok yang tersusun dari genesis hingga pucuk.
    pub daftar_blok: Vec<Blok>,
}

impl Default for RantaiBlok {
    fn default() -> Self {
        Self::baru()
    }
}

impl RantaiBlok {
    /// Membuat rantai baru yang hanya berisi blok genesis.
    pub fn baru() -> Self {
        Self {
            daftar_blok: vec![Blok::buat_blok_genesis()],
        }
    }

    /// Membangun rantai dari daftar blok yang sudah ada, lalu memvalidasi
    /// integritasnya.
    ///
    /// Dipakai saat memulihkan rantai dari penyimpanan.
    pub fn dari_daftar_blok(daftar_blok: Vec<Blok>) -> Result<Self, GalatBlockchain> {
        let rantai = Self { daftar_blok };
        rantai.validasi_integritas()?;
        Ok(rantai)
    }

    /// Ketinggian pucuk rantai (indeks blok terakhir).
    pub fn tinggi(&self) -> u64 {
        self.daftar_blok.last().map(|b| b.indeks).unwrap_or(0)
    }

    /// Jumlah blok pada rantai.
    pub fn jumlah_blok(&self) -> usize {
        self.daftar_blok.len()
    }

    /// Referensi ke blok pucuk.
    pub fn blok_terakhir(&self) -> Result<&Blok, GalatBlockchain> {
        self.daftar_blok.last().ok_or(GalatBlockchain::RantaiKosong)
    }

    /// Mengambil blok berdasarkan ketinggian.
    pub fn ambil_blok(&self, indeks: u64) -> Option<&Blok> {
        self.daftar_blok.get(indeks as usize)
    }

    /// Tingkat kesulitan yang diwajibkan untuk blok berikutnya.
    pub fn hitung_kesulitan_berikutnya(&self) -> u32 {
        kesulitan_berikutnya_untuk(&self.daftar_blok)
    }

    /// Total kerja kumulatif rantai, dipakai untuk memilih rantai terberat.
    ///
    /// Setiap blok menyumbang `16^kesulitan` satuan kerja.
    pub fn kerja_kumulatif(&self) -> u128 {
        self.daftar_blok
            .iter()
            .map(|blok| 16u128.saturating_pow(blok.tingkat_kesulitan))
            .fold(0u128, |akumulasi, kerja| akumulasi.saturating_add(kerja))
    }

    /// Total nilai hadiah yang telah diterbitkan sepanjang rantai.
    pub fn total_hadiah_diterbitkan(&self) -> u64 {
        self.daftar_blok
            .iter()
            .filter_map(|blok| blok.transaksi_hadiah())
            .fold(0u64, |akumulasi, tx| akumulasi.saturating_add(tx.jumlah))
    }

    /// Total transaksi transfer pada seluruh rantai.
    pub fn total_transfer(&self) -> usize {
        self.daftar_blok.iter().map(|b| b.jumlah_transfer()).sum()
    }

    /// Rata-rata waktu antar blok pada `jendela` blok terakhir, dalam detik.
    ///
    /// Mengembalikan `None` bila rantai belum memiliki cukup blok.
    pub fn rata_rata_waktu_blok(&self, jendela: usize) -> Option<f64> {
        let jumlah = self.daftar_blok.len();

        // Blok genesis memakai waktu tetap yang tidak mencerminkan laju jaringan,
        // sehingga ia tidak pernah dipakai sebagai titik awal perhitungan.
        let indeks_awal_terkecil = 2;

        if jendela < 2 || jumlah <= indeks_awal_terkecil {
            return None;
        }

        let awal = jumlah
            .saturating_sub(jendela)
            .max(indeks_awal_terkecil)
            .min(jumlah - 1);

        let pertama = &self.daftar_blok[awal - 1];
        let terakhir = &self.daftar_blok[jumlah - 1];
        let selisih = terakhir.waktu_dibuat - pertama.waktu_dibuat;
        let interval = (jumlah - awal) as f64;

        if interval <= 0.0 {
            return None;
        }

        Some(selisih as f64 / interval)
    }

    /// Memvalidasi struktur blok baru terhadap pucuk rantai.
    ///
    /// Parameter `sekarang` adalah stempel waktu Unix saat ini, dipakai untuk
    /// menolak blok yang stempel waktunya terlalu jauh di masa depan.
    pub fn validasi_struktur_blok(
        &self,
        blok: &Blok,
        sekarang: i64,
    ) -> Result<(), GalatBlockchain> {
        let pucuk = self.blok_terakhir()?;

        // 1. Indeks berurutan.
        let indeks_diharapkan = pucuk.indeks + 1;
        if blok.indeks != indeks_diharapkan {
            return Err(GalatBlockchain::IndeksTidakBerurutan {
                diharapkan: indeks_diharapkan,
                ditemukan: blok.indeks,
            });
        }

        // 2. Keterikatan hash.
        if blok.hash_sebelumnya != pucuk.hash {
            return Err(GalatBlockchain::HashSebelumnyaTidakCocok {
                indeks: blok.indeks,
                diharapkan: pucuk.hash.clone(),
                ditemukan: blok.hash_sebelumnya.clone(),
            });
        }

        // 3. Batasan waktu.
        if blok.waktu_dibuat <= pucuk.waktu_dibuat {
            return Err(GalatBlockchain::WaktuTidakValid {
                indeks: blok.indeks,
                alasan: format!(
                    "stempel waktu {} tidak lebih baru dari blok sebelumnya ({})",
                    blok.waktu_dibuat, pucuk.waktu_dibuat
                ),
            });
        }

        if blok.waktu_dibuat > sekarang + TOLERANSI_WAKTU_MASA_DEPAN_DETIK {
            return Err(GalatBlockchain::WaktuTidakValid {
                indeks: blok.indeks,
                alasan: format!(
                    "stempel waktu {} melewati toleransi {} detik dari waktu server {}",
                    blok.waktu_dibuat, TOLERANSI_WAKTU_MASA_DEPAN_DETIK, sekarang
                ),
            });
        }

        // 4. Kesulitan sesuai aturan retarget.
        let kesulitan_diharapkan = self.hitung_kesulitan_berikutnya();
        if blok.tingkat_kesulitan != kesulitan_diharapkan {
            return Err(GalatBlockchain::KesulitanTidakSesuai {
                indeks: blok.indeks,
                diharapkan: kesulitan_diharapkan,
                ditemukan: blok.tingkat_kesulitan,
            });
        }

        // 5. Integritas hash header.
        let hash_seharusnya = blok.hitung_ulang_hash();
        if blok.hash != hash_seharusnya {
            return Err(GalatBlockchain::HashTidakValid {
                diharapkan: hash_seharusnya,
                ditemukan: blok.hash.clone(),
            });
        }

        // 6. Bukti kerja.
        if !MesinKonsensus::verifikasi_bukti_kerja(blok) {
            return Err(GalatBlockchain::BuktiKerjaTidakValid {
                tingkat_kesulitan: blok.tingkat_kesulitan,
            });
        }

        // 7–10. Validasi isi blok.
        validasi_isi_blok(blok)
    }

    /// Menambahkan blok ke rantai setelah lolos validasi struktur.
    pub fn tambah_blok(&mut self, blok: Blok, sekarang: i64) -> Result<(), GalatBlockchain> {
        self.validasi_struktur_blok(&blok, sekarang)?;
        self.daftar_blok.push(blok);
        Ok(())
    }

    /// Memvalidasi integritas matematis seluruh rantai dari genesis hingga pucuk.
    ///
    /// Pemeriksaan dilakukan tanpa memandang waktu saat ini, sehingga rantai lama
    /// tetap dapat diverifikasi ulang kapan pun.
    pub fn validasi_integritas(&self) -> Result<(), GalatBlockchain> {
        let genesis = self
            .daftar_blok
            .first()
            .ok_or_else(|| GalatBlockchain::GenesisTidakSah {
                alasan: "rantai tidak memiliki blok genesis".to_string(),
            })?;

        validasi_genesis(genesis)?;

        for i in 1..self.daftar_blok.len() {
            let blok = &self.daftar_blok[i];
            let sebelumnya = &self.daftar_blok[i - 1];

            if blok.indeks != sebelumnya.indeks + 1 {
                return Err(GalatBlockchain::IndeksTidakBerurutan {
                    diharapkan: sebelumnya.indeks + 1,
                    ditemukan: blok.indeks,
                });
            }

            if blok.hash_sebelumnya != sebelumnya.hash {
                return Err(GalatBlockchain::HashSebelumnyaTidakCocok {
                    indeks: blok.indeks,
                    diharapkan: sebelumnya.hash.clone(),
                    ditemukan: blok.hash_sebelumnya.clone(),
                });
            }

            if blok.waktu_dibuat <= sebelumnya.waktu_dibuat {
                return Err(GalatBlockchain::WaktuTidakValid {
                    indeks: blok.indeks,
                    alasan: "stempel waktu tidak naik secara monoton".to_string(),
                });
            }

            let kesulitan_diharapkan = kesulitan_berikutnya_untuk(&self.daftar_blok[..i]);
            if blok.tingkat_kesulitan != kesulitan_diharapkan {
                return Err(GalatBlockchain::KesulitanTidakSesuai {
                    indeks: blok.indeks,
                    diharapkan: kesulitan_diharapkan,
                    ditemukan: blok.tingkat_kesulitan,
                });
            }

            let hash_seharusnya = blok.hitung_ulang_hash();
            if blok.hash != hash_seharusnya {
                return Err(GalatBlockchain::HashTidakValid {
                    diharapkan: hash_seharusnya,
                    ditemukan: blok.hash.clone(),
                });
            }

            if !MesinKonsensus::verifikasi_bukti_kerja(blok) {
                return Err(GalatBlockchain::BuktiKerjaTidakValid {
                    tingkat_kesulitan: blok.tingkat_kesulitan,
                });
            }

            validasi_isi_blok(blok)?;
        }

        Ok(())
    }

    /// Mengganti rantai saat ini dengan rantai kandidat yang lebih berat.
    ///
    /// Rantai kandidat harus lolos validasi integritas penuh dan memiliki kerja
    /// kumulatif lebih besar. Ini adalah dasar penanganan *reorganisasi* saat
    /// nanti rantai terhubung ke peer lain.
    pub fn adopsi_rantai_lebih_berat(
        &mut self,
        kandidat: RantaiBlok,
    ) -> Result<bool, GalatBlockchain> {
        kandidat.validasi_integritas()?;

        if kandidat.kerja_kumulatif() <= self.kerja_kumulatif() {
            return Ok(false);
        }

        *self = kandidat;
        Ok(true)
    }
}

/// Memvalidasi blok genesis secara ketat.
fn validasi_genesis(genesis: &Blok) -> Result<(), GalatBlockchain> {
    if genesis.indeks != 0 {
        return Err(GalatBlockchain::GenesisTidakSah {
            alasan: format!("indeks genesis harus 0, ditemukan {}", genesis.indeks),
        });
    }

    let hash_nol = "0".repeat(64);
    if genesis.hash_sebelumnya != hash_nol {
        return Err(GalatBlockchain::GenesisTidakSah {
            alasan: "hash_sebelumnya genesis harus 64 karakter nol".to_string(),
        });
    }

    let hash_seharusnya = genesis.hitung_ulang_hash();
    if genesis.hash != hash_seharusnya {
        return Err(GalatBlockchain::GenesisTidakSah {
            alasan: "hash genesis tidak cocok dengan hasil perhitungan ulang".to_string(),
        });
    }

    if !MesinKonsensus::verifikasi_bukti_kerja(genesis) {
        return Err(GalatBlockchain::GenesisTidakSah {
            alasan: "genesis tidak memenuhi bukti kerja".to_string(),
        });
    }

    if genesis.akar_transaksi != genesis.akar_transaksi_seharusnya() {
        return Err(GalatBlockchain::GenesisTidakSah {
            alasan: "akar transaksi genesis tidak cocok".to_string(),
        });
    }

    Ok(())
}

/// Memvalidasi isi blok: hash transaksi, Merkle root, posisi hadiah, dan batas nilai.
fn validasi_isi_blok(blok: &Blok) -> Result<(), GalatBlockchain> {
    if blok.daftar_transaksi.len() > BATAS_TRANSAKSI_PER_BLOK {
        return Err(GalatBlockchain::JumlahTransaksiMelebihiBatas {
            indeks: blok.indeks,
            ditemukan: blok.daftar_transaksi.len(),
            batas: BATAS_TRANSAKSI_PER_BLOK,
        });
    }

    if blok.akar_transaksi != blok.akar_transaksi_seharusnya() {
        return Err(GalatBlockchain::AkarTransaksiTidakCocok {
            indeks: blok.indeks,
        });
    }

    for transaksi in &blok.daftar_transaksi {
        if transaksi.hash != transaksi.hitung_ulang_hash() {
            return Err(GalatBlockchain::TransaksiTidakSah {
                hash_transaksi: transaksi.hash.clone(),
                alasan: "hash transaksi tidak cocok dengan isinya".to_string(),
            });
        }
        transaksi.validasi_bentuk()?;

        // Penerbitan koin hanya boleh berupa hadiah penambang atau faucet.
        if transaksi.jenis == JenisTransaksi::Genesis {
            return Err(GalatBlockchain::PenerbitanTidakSah {
                indeks: blok.indeks,
            });
        }
    }

    // Hadiah harus tunggal dan berada di posisi pertama.
    let posisi_hadiah: Vec<usize> = blok
        .daftar_transaksi
        .iter()
        .enumerate()
        .filter(|(_, tx)| tx.apakah_coinbase())
        .map(|(i, _)| i)
        .collect();

    if posisi_hadiah.len() > 1 {
        return Err(GalatBlockchain::CoinbaseTidakSah {
            indeks: blok.indeks,
        });
    }

    if let Some(&posisi) = posisi_hadiah.first() {
        if posisi != 0 {
            return Err(GalatBlockchain::CoinbaseTidakSah {
                indeks: blok.indeks,
            });
        }

        let hadiah = &blok.daftar_transaksi[0];
        let batas = hadiah_pada_tinggi(blok.indeks)
            .checked_add(blok.total_biaya()?)
            .ok_or_else(|| GalatBlockchain::AritmatikaTidakValid {
                konteks: format!("batas hadiah blok #{}", blok.indeks),
            })?;

        if hadiah.jumlah > batas {
            return Err(GalatBlockchain::CoinbaseMelebihiHadiah {
                indeks: blok.indeks,
                jumlah: hadiah.jumlah,
                batas,
            });
        }
    }

    Ok(())
}

/// Menghitung tingkat kesulitan untuk blok berikutnya berdasarkan daftar blok.
///
/// Algoritma retarget berjalan setiap [`JARAK_RETARGET`] blok. Jendela diukur
/// dari blok tertua pada jendela hingga pucuk:
///
/// * Waktu tempuh kurang dari setengah target → kesulitan naik satu.
/// * Waktu tempuh lebih dari dua kali target → kesulitan turun satu.
/// * Selain itu → kesulitan tetap.
fn kesulitan_berikutnya_untuk(daftar: &[Blok]) -> u32 {
    let Some(pucuk) = daftar.last() else {
        return KESULITAN_MINIMUM;
    };

    let kesulitan_sekarang = pucuk.tingkat_kesulitan;
    let tinggi_berikut = daftar.len() as u64;
    let jarak = JARAK_RETARGET as usize;

    // Retarget hanya terjadi pada kelipatan jarak, dan hanya bila jendela penuh
    // sudah tersedia.
    if JARAK_RETARGET == 0 || tinggi_berikut % JARAK_RETARGET != 0 || daftar.len() < jarak {
        return kesulitan_sekarang;
    }

    let awal = &daftar[daftar.len() - jarak];
    let durasi = pucuk.waktu_dibuat - awal.waktu_dibuat;
    let target = JARAK_RETARGET as i64 * WAKTU_BLOK_TARGET_DETIK;

    if durasi < target / 2 {
        (kesulitan_sekarang + 1).min(KESULITAN_MAKSIMUM)
    } else if durasi > target * 2 {
        kesulitan_sekarang.saturating_sub(1).max(KESULITAN_MINIMUM)
    } else {
        kesulitan_sekarang
    }
}

#[cfg(test)]
mod uji_rantai {
    use super::*;
    use crate::konsensus::MesinKonsensus;
    use crate::transaksi::Transaksi;
    use std::sync::atomic::AtomicBool;

    /// Menambang blok lanjutan dengan transaksi kosong pada waktu tertentu.
    fn tambang_lanjutan(rantai: &RantaiBlok, waktu: i64) -> Blok {
        let sinyal = AtomicBool::new(false);
        let pucuk = rantai.blok_terakhir().expect("rantai punya pucuk");
        MesinKonsensus::tambang_blok(
            pucuk.indeks + 1,
            pucuk.hash.clone(),
            vec![],
            rantai.hitung_kesulitan_berikutnya(),
            waktu,
            &sinyal,
        )
        .expect("penambangan berhasil")
    }

    #[test]
    fn rantai_baru_valid() {
        let rantai = RantaiBlok::baru();
        assert_eq!(rantai.jumlah_blok(), 1);
        assert_eq!(rantai.tinggi(), 0);
        assert!(rantai.validasi_integritas().is_ok());
    }

    #[test]
    fn tambah_blok_valid_diterima() {
        let mut rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let blok = tambang_lanjutan(&rantai, waktu);

        assert!(rantai.tambah_blok(blok, waktu).is_ok());
        assert_eq!(rantai.jumlah_blok(), 2);
        assert!(rantai.validasi_integritas().is_ok());
    }

    #[test]
    fn blok_dengan_indeks_salah_ditolak() {
        let mut rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let mut blok = tambang_lanjutan(&rantai, waktu);
        blok.indeks = 5;
        blok.hash = blok.hitung_ulang_hash();

        assert!(matches!(
            rantai.tambah_blok(blok, waktu),
            Err(GalatBlockchain::IndeksTidakBerurutan { .. })
        ));
    }

    #[test]
    fn blok_dengan_hash_sebelumnya_palsu_ditolak() {
        let mut rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let mut blok = tambang_lanjutan(&rantai, waktu);
        blok.hash_sebelumnya = "f".repeat(64);
        blok.hash = blok.hitung_ulang_hash();

        assert!(matches!(
            rantai.tambah_blok(blok, waktu),
            Err(GalatBlockchain::HashSebelumnyaTidakCocok { .. })
        ));
    }

    #[test]
    fn blok_dengan_stempel_waktu_mundur_ditolak() {
        let mut rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat - 5;
        let blok = tambang_lanjutan(&rantai, waktu);

        assert!(matches!(
            rantai.tambah_blok(blok, waktu),
            Err(GalatBlockchain::WaktuTidakValid { .. })
        ));
    }

    #[test]
    fn blok_dengan_stempel_waktu_masa_depan_ditolak() {
        let mut rantai = RantaiBlok::baru();
        let waktu = 2_000_000_000;
        let blok = tambang_lanjutan(&rantai, waktu);

        assert!(matches!(
            rantai.tambah_blok(blok, waktu - 10_000),
            Err(GalatBlockchain::WaktuTidakValid { .. })
        ));
    }

    #[test]
    fn blok_dengan_akar_merkle_palsu_ditolak() {
        let rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let pucuk = rantai.blok_terakhir().expect("pucuk");
        let sinyal = AtomicBool::new(false);

        // Tambang blok yang sah terlebih dahulu.
        let mut blok = MesinKonsensus::tambang_blok(
            pucuk.indeks + 1,
            pucuk.hash.clone(),
            vec![Transaksi::buat_hadiah(
                1,
                &"a".repeat(64),
                hadiah_pada_tinggi(1),
            )],
            rantai.hitung_kesulitan_berikutnya(),
            waktu,
            &sinyal,
        )
        .expect("penambangan berhasil");

        // Ganti isi blok tanpa memperbarui akar Merkle. Header tidak berubah,
        // sehingga hash dan bukti kerja tetap lolos — satu-satunya yang gagal
        // adalah pemeriksaan komitmen transaksi.
        blok.daftar_transaksi = vec![Transaksi::buat_hadiah(
            1,
            &"b".repeat(64),
            hadiah_pada_tinggi(1),
        )];

        assert!(matches!(
            rantai.validasi_struktur_blok(&blok, waktu),
            Err(GalatBlockchain::AkarTransaksiTidakCocok { .. })
        ));
    }

    #[test]
    fn kesulitan_yang_diturunkan_ditolak() {
        let rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let pucuk = rantai.blok_terakhir().expect("pucuk");
        let sinyal = AtomicBool::new(false);

        // Tambang dengan kesulitan 1 padahal rantai mewajibkan kesulitan genesis.
        let blok = MesinKonsensus::tambang_blok(
            pucuk.indeks + 1,
            pucuk.hash.clone(),
            vec![],
            1,
            waktu,
            &sinyal,
        )
        .expect("penambangan berhasil");

        assert!(matches!(
            rantai.validasi_struktur_blok(&blok, waktu),
            Err(GalatBlockchain::KesulitanTidakSesuai { .. })
        ));
    }

    #[test]
    fn hadiah_melebihi_batas_ditolak() {
        let rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let pucuk = rantai.blok_terakhir().expect("pucuk");
        let sinyal = AtomicBool::new(false);

        let hadiah_berlebih = hadiah_pada_tinggi(1) + 1;
        let blok = MesinKonsensus::tambang_blok(
            1,
            pucuk.hash.clone(),
            vec![Transaksi::buat_hadiah(1, &"a".repeat(64), hadiah_berlebih)],
            rantai.hitung_kesulitan_berikutnya(),
            waktu,
            &sinyal,
        )
        .expect("penambangan berhasil");

        assert!(matches!(
            rantai.validasi_struktur_blok(&blok, waktu),
            Err(GalatBlockchain::CoinbaseMelebihiHadiah { .. })
        ));
    }

    #[test]
    fn hadiah_ditambah_biaya_diterima() {
        let rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let pucuk = rantai.blok_terakhir().expect("pucuk");
        let sinyal = AtomicBool::new(false);

        let biaya = 25_000u64;
        let blok = MesinKonsensus::tambang_blok(
            1,
            pucuk.hash.clone(),
            vec![
                Transaksi::buat_hadiah(1, &"a".repeat(64), hadiah_pada_tinggi(1) + biaya),
                Transaksi::buat_transfer("b".repeat(64), "c".repeat(64), 1_000, biaya, 1),
            ],
            rantai.hitung_kesulitan_berikutnya(),
            waktu,
            &sinyal,
        )
        .expect("penambangan berhasil");

        assert!(rantai.validasi_struktur_blok(&blok, waktu).is_ok());
    }

    #[test]
    fn hadiah_bukan_di_posisi_pertama_ditolak() {
        let rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let pucuk = rantai.blok_terakhir().expect("pucuk");
        let sinyal = AtomicBool::new(false);

        let blok = MesinKonsensus::tambang_blok(
            1,
            pucuk.hash.clone(),
            vec![
                Transaksi::buat_transfer("b".repeat(64), "c".repeat(64), 1, 1, 1),
                Transaksi::buat_hadiah(1, &"a".repeat(64), hadiah_pada_tinggi(1)),
            ],
            rantai.hitung_kesulitan_berikutnya(),
            waktu,
            &sinyal,
        )
        .expect("penambangan berhasil");

        assert!(matches!(
            rantai.validasi_struktur_blok(&blok, waktu),
            Err(GalatBlockchain::CoinbaseTidakSah { .. })
        ));
    }

    #[test]
    fn manipulasi_genesis_terdeteksi() {
        let mut rantai = RantaiBlok::baru();
        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let blok = tambang_lanjutan(&rantai, waktu);
        rantai.tambah_blok(blok, waktu).expect("blok valid");

        rantai.daftar_blok[0].hash = "manipulasi".to_string();
        assert!(rantai.validasi_integritas().is_err());
    }

    #[test]
    fn kerja_kumulatif_naik_bersama_rantai() {
        let mut rantai = RantaiBlok::baru();
        let kerja_awal = rantai.kerja_kumulatif();

        let waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let blok = tambang_lanjutan(&rantai, waktu);
        rantai.tambah_blok(blok, waktu).expect("blok valid");

        assert!(rantai.kerja_kumulatif() > kerja_awal);
    }

    #[test]
    fn adopsi_rantai_lebih_pendek_ditolak() {
        let rantai = RantaiBlok::baru();
        let mut kandidat = RantaiBlok::baru();
        let waktu = kandidat.blok_terakhir().expect("pucuk").waktu_dibuat + 12;
        let blok = tambang_lanjutan(&kandidat, waktu);
        kandidat.tambah_blok(blok, waktu).expect("blok valid");

        // Rantai kandidat lebih panjang, jadi harus diterima.
        let mut salinan = rantai.clone();
        assert!(salinan.adopsi_rantai_lebih_berat(kandidat).expect("valid"));

        // Rantai dengan kerja lebih kecil harus ditolak.
        let lebih_pendek = RantaiBlok::baru();
        let mut salinan2 = salinan.clone();
        assert!(!salinan2
            .adopsi_rantai_lebih_berat(lebih_pendek)
            .expect("valid"));
    }

    #[test]
    fn retarget_menaikkan_kesulitan_saat_blok_terlalu_cepat() {
        let mut rantai = RantaiBlok::baru();
        let mut waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat;

        // Tambang JARAK_RETARGET blok dengan selisih 1 detik (jauh di bawah target).
        for _ in 0..JARAK_RETARGET {
            waktu += 1;
            let blok = tambang_lanjutan(&rantai, waktu);
            rantai.tambah_blok(blok, waktu).expect("blok valid");
        }

        assert!(
            rantai.hitung_kesulitan_berikutnya() > KESULITAN_MINIMUM,
            "kesulitan seharusnya naik setelah blok terlalu cepat"
        );
    }

    #[test]
    fn rata_rata_waktu_blok_dihitung() {
        let mut rantai = RantaiBlok::baru();
        let mut waktu = rantai.blok_terakhir().expect("pucuk").waktu_dibuat;

        for _ in 0..4 {
            waktu += 10;
            let blok = tambang_lanjutan(&rantai, waktu);
            rantai.tambah_blok(blok, waktu).expect("blok valid");
        }

        let rata_rata = rantai.rata_rata_waktu_blok(5).expect("cukup blok");
        assert!((rata_rata - 10.0).abs() < 0.001);
    }
}
