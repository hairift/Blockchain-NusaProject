//! Mesin konsensus Proof-of-Work.
//!
//! Penambangan di NusaChain sengaja dibuat sederhana dan mudah diaudit: cari
//! nilai `nonce` terkecil sehingga `SHA-256(header) < 0x000...` dengan jumlah
//! awalan nol sesuai tingkat kesulitan.
//!
//! # Pembatalan penambangan
//!
//! Proses tambang dapat berjalan lama. Bila dijalankan langsung di dalam
//! handler HTTP, seluruh runtime Tokio akan terblokir. Karena itu fungsi tambang
//! menerima [`AtomicBool`] sebagai sinyal batal dan **selalu** memeriksanya
//! secara berkala. Pemanggil menjalankannya lewat `spawn_blocking` sehingga
//! pembatalan tetap responsif.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::blok::Blok;
use crate::kripto::akar_merkle;
use crate::transaksi::Transaksi;

/// Seberapa sering sinyal pembatalan diperiksa (dalam iterasi nonce).
///
/// Nilai ini menjaga agar pembatalan terasa seketika tanpa memanggil operasi
/// atomik pada setiap iterasi hashing.
const INTERVAL_CEK_BATAL: u64 = 4_096;

/// Mesin konsensus Proof-of-Work.
pub struct MesinKonsensus;

impl MesinKonsensus {
    /// Menambang blok baru hingga memenuhi target kesulitan.
    ///
    /// # Parameter
    ///
    /// * `indeks` — ketinggian blok yang ditambang.
    /// * `hash_sebelumnya` — hash header blok pucuk.
    /// * `daftar_transaksi` — isi blok.
    /// * `tingkat_kesulitan` — jumlah awalan nol yang diwajibkan.
    /// * `waktu_dibuat` — stempel waktu blok (detik Unix).
    /// * `sinyal_batal` — bila bernilai `true`, penambangan berhenti.
    ///
    /// # Nilai kembali
    ///
    /// `Some(blok)` bila nonce ditemukan, `None` bila penambangan dibatalkan.
    pub fn tambang_blok(
        indeks: u64,
        hash_sebelumnya: String,
        daftar_transaksi: Vec<Transaksi>,
        tingkat_kesulitan: u32,
        waktu_dibuat: i64,
        sinyal_batal: &AtomicBool,
    ) -> Option<Blok> {
        let hash_transaksi: Vec<String> =
            daftar_transaksi.iter().map(|tx| tx.hash.clone()).collect();
        let akar_transaksi = akar_merkle(&hash_transaksi);
        let target = "0".repeat(tingkat_kesulitan as usize);

        let mut nonce: u64 = 0;
        let mut iterasi: u64 = 0;

        loop {
            let kandidat = Blok {
                indeks,
                waktu_dibuat,
                hash_sebelumnya: hash_sebelumnya.clone(),
                akar_transaksi: akar_transaksi.clone(),
                tingkat_kesulitan,
                nonce,
                hash: String::new(),
                daftar_transaksi: Vec::new(),
            };
            let hash = kandidat.hitung_ulang_hash();

            if hash.starts_with(&target) {
                return Some(Blok {
                    hash,
                    daftar_transaksi,
                    ..kandidat
                });
            }

            iterasi += 1;
            if iterasi % INTERVAL_CEK_BATAL == 0 && sinyal_batal.load(Ordering::Relaxed) {
                return None;
            }

            nonce = nonce.wrapping_add(1);
        }
    }

    /// Memverifikasi bahwa blok benar-benar memenuhi bukti kerja.
    ///
    /// Dua hal diperiksa: hash harus cocok dengan hasil perhitungan ulang header,
    /// dan hash harus memenuhi target awalan nol.
    pub fn verifikasi_bukti_kerja(blok: &Blok) -> bool {
        if blok.hash != blok.hitung_ulang_hash() {
            return false;
        }
        blok.apakah_memenuhi_kesulitan()
    }

    /// Menghitung perkiraan jumlah hash yang dibutuhkan untuk satu blok.
    ///
    /// Dipakai untuk menampilkan tingkat kesulitan dalam satuan yang mudah
    /// dipahami pada antarmuka.
    pub fn perkiraan_hash_per_blok(tingkat_kesulitan: u32) -> u64 {
        // Setiap tambahan satu digit heksadesimal nol berarti 16 kali lebih sulit.
        16u64.saturating_pow(tingkat_kesulitan)
    }
}

#[cfg(test)]
mod uji_konsensus {
    use super::*;

    fn sinyal_aktif() -> AtomicBool {
        AtomicBool::new(false)
    }

    #[test]
    fn penambangan_menghasilkan_blok_valid() {
        let sinyal = sinyal_aktif();
        let blok =
            MesinKonsensus::tambang_blok(1, "0".repeat(64), vec![], 3, 1_700_000_100, &sinyal)
                .expect("penambangan seharusnya berhasil");

        assert!(blok.hash.starts_with("000"));
        assert!(MesinKonsensus::verifikasi_bukti_kerja(&blok));
    }

    #[test]
    fn penambangan_dapat_dibatalkan() {
        let sinyal = AtomicBool::new(true);
        // Kesulitan tinggi memastikan pembatalan terjadi sebelum nonce ditemukan.
        let hasil =
            MesinKonsensus::tambang_blok(1, "0".repeat(64), vec![], 8, 1_700_000_100, &sinyal);

        assert!(
            hasil.is_none(),
            "penambangan harus berhenti saat dibatalkan"
        );
    }

    #[test]
    fn verifikasi_menolak_hash_yang_dimanipulasi() {
        let sinyal = sinyal_aktif();
        let mut blok =
            MesinKonsensus::tambang_blok(1, "0".repeat(64), vec![], 2, 1_700_000_100, &sinyal)
                .expect("penambangan berhasil");

        blok.nonce = blok.nonce.wrapping_add(1);
        assert!(!MesinKonsensus::verifikasi_bukti_kerja(&blok));
    }

    #[test]
    fn verifikasi_menolak_target_yang_tidak_terpenuhi() {
        let sinyal = sinyal_aktif();
        let mut blok =
            MesinKonsensus::tambang_blok(1, "0".repeat(64), vec![], 2, 1_700_000_100, &sinyal)
                .expect("penambangan berhasil");

        // Naikkan target kesulitan tanpa menambang ulang: hash lama tidak lagi
        // memenuhi awalan nol yang baru, dan hash tidak cocok dengan header.
        blok.tingkat_kesulitan = 5;
        assert!(!MesinKonsensus::verifikasi_bukti_kerja(&blok));
    }

    #[test]
    fn perkiraan_hash_mengikuti_pangkat_16() {
        assert_eq!(MesinKonsensus::perkiraan_hash_per_blok(0), 1);
        assert_eq!(MesinKonsensus::perkiraan_hash_per_blok(3), 4_096);
    }
}
