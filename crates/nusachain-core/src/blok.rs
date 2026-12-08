//! Struktur blok dan komitmen transaksi.
//!
//! Sebuah blok terdiri dari dua bagian konseptual:
//!
//! * **Header** — semua field yang masuk ke dalam hash konsensus.
//! * **Daftar transaksi** — isi blok, terikat ke header melalui `akar_transaksi`.
//!
//! Pemisahan ini penting: hash blok hanya dihitung dari header, sehingga ukuran
//! blok tidak memperlambat verifikasi header dan struktur datanya sama dengan
//! rantai blok sungguhan.

use serde::{Deserialize, Serialize};

use crate::encoding::encode_header_blok;
use crate::galat::GalatBlockchain;
use crate::konstanta::{KESULITAN_GENESIS, UNIT_PER_NUSA, WAKTU_GENESIS_UNIX};
use crate::kripto::{akar_merkle, buat_bukti_merkle, hitung_hash_sha256, BuktiMerkle};
use crate::transaksi::{JenisTransaksi, Transaksi};

/// Satu blok pada rantai NusaChain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blok {
    /// Ketinggian blok (0 untuk blok genesis).
    pub indeks: u64,
    /// Stempel waktu pembuatan blok (detik Unix).
    pub waktu_dibuat: i64,
    /// Hash header blok sebelumnya (64 karakter heksadesimal).
    pub hash_sebelumnya: String,
    /// Akar Merkle dari seluruh hash transaksi pada blok ini.
    pub akar_transaksi: String,
    /// Tingkat kesulitan Proof-of-Work (jumlah awalan nol pada hash).
    pub tingkat_kesulitan: u32,
    /// Nilai nonce yang memenuhi target kesulitan.
    pub nonce: u64,
    /// Hash header blok ini.
    pub hash: String,
    /// Transaksi yang tercatat pada blok ini.
    pub daftar_transaksi: Vec<Transaksi>,
}

impl Blok {
    /// Menyusun blok baru dan menghitung hash-nya.
    pub fn buat_blok_baru(
        indeks: u64,
        hash_sebelumnya: String,
        daftar_transaksi: Vec<Transaksi>,
        tingkat_kesulitan: u32,
        nonce: u64,
        waktu_dibuat: i64,
    ) -> Self {
        let akar_transaksi = akar_dari(&daftar_transaksi);

        let mut blok = Self {
            indeks,
            waktu_dibuat,
            hash_sebelumnya,
            akar_transaksi,
            tingkat_kesulitan,
            nonce,
            hash: String::new(),
            daftar_transaksi,
        };
        blok.hash = blok.hitung_ulang_hash();
        blok
    }

    /// Membangun blok genesis yang sepenuhnya deterministik.
    ///
    /// Nilai `nonce` ditemukan dengan menambang sungguhan (bukan ditulis manual)
    /// agar aturan Proof-of-Work juga berlaku pada blok pertama.
    pub fn buat_blok_genesis() -> Self {
        let indeks = 0;
        let waktu_dibuat = WAKTU_GENESIS_UNIX;
        let hash_sebelumnya = "0".repeat(64);
        let akar_transaksi = akar_merkle(&[]);
        let tingkat_kesulitan = KESULITAN_GENESIS;
        let target = "0".repeat(tingkat_kesulitan as usize);

        let mut nonce = 0u64;
        loop {
            let kandidat = Self {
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
                return Self { hash, ..kandidat };
            }

            nonce = nonce.wrapping_add(1);
        }
    }

    /// Menghitung ulang hash header dari encoding kanonikal.
    pub fn hitung_ulang_hash(&self) -> String {
        hitung_hash_sha256(&encode_header_blok(self))
    }

    /// Memeriksa apakah hash blok memenuhi target kesulitan.
    pub fn apakah_memenuhi_kesulitan(&self) -> bool {
        let target = "0".repeat(self.tingkat_kesulitan as usize);
        self.hash.starts_with(&target)
    }

    /// Menghitung akar Merkle yang seharusnya dari daftar transaksi.
    pub fn akar_transaksi_seharusnya(&self) -> String {
        akar_dari(&self.daftar_transaksi)
    }

    /// Mengambil transaksi hadiah penambang bila ada.
    pub fn transaksi_hadiah(&self) -> Option<&Transaksi> {
        self.daftar_transaksi.iter().find(|tx| tx.apakah_coinbase())
    }

    /// Alamat penambang yang menerima hadiah blok.
    pub fn alamat_penambang(&self) -> Option<&str> {
        self.transaksi_hadiah().map(|tx| tx.penerima.as_str())
    }

    /// Total biaya transaksi pada blok, dalam satuan terkecil.
    ///
    /// Mengembalikan galat bila penjumlahan meluap.
    pub fn total_biaya(&self) -> Result<u64, GalatBlockchain> {
        let mut total: u64 = 0;
        for transaksi in &self.daftar_transaksi {
            total = total
                .checked_add(transaksi.biaya_transaksi)
                .ok_or_else(|| GalatBlockchain::AritmatikaTidakValid {
                    konteks: format!("total biaya blok #{}", self.indeks),
                })?;
        }
        Ok(total)
    }

    /// Jumlah transaksi transfer (bukan penerbitan) pada blok.
    pub fn jumlah_transfer(&self) -> usize {
        self.daftar_transaksi
            .iter()
            .filter(|tx| tx.jenis == JenisTransaksi::Transfer)
            .count()
    }

    /// Daftar hash transaksi pada blok, berurutan.
    pub fn daftar_hash_transaksi(&self) -> Vec<String> {
        self.daftar_transaksi
            .iter()
            .map(|tx| tx.hash.clone())
            .collect()
    }

    /// Membuat bukti inklusi Merkle untuk transaksi pada posisi tertentu.
    pub fn bukti_transaksi(&self, posisi: usize) -> Option<BuktiMerkle> {
        buat_bukti_merkle(&self.daftar_hash_transaksi(), posisi)
    }

    /// Total nilai yang dipindahkan oleh seluruh transaksi transfer.
    pub fn total_nilai_transfer(&self) -> u64 {
        self.daftar_transaksi
            .iter()
            .filter(|tx| tx.jenis == JenisTransaksi::Transfer)
            .fold(0u64, |akumulasi, tx| akumulasi.saturating_add(tx.jumlah))
    }

    /// Ringkasan satu baris untuk log.
    pub fn ringkas(&self) -> String {
        format!(
            "#{} {} tx, {} NUSA, kesulitan {}",
            self.indeks,
            self.daftar_transaksi.len(),
            format_nusa(self.total_nilai_transfer()),
            self.tingkat_kesulitan
        )
    }
}

/// Menghitung akar Merkle dari daftar transaksi.
fn akar_dari(daftar_transaksi: &[Transaksi]) -> String {
    let hash: Vec<String> = daftar_transaksi.iter().map(|tx| tx.hash.clone()).collect();
    akar_merkle(&hash)
}

/// Memformat satuan terkecil menjadi string NUSA dengan 8 angka desimal,
/// lalu memangkas nol di belakang koma.
pub fn format_nusa(unit: u64) -> String {
    let bulat = unit / UNIT_PER_NUSA;
    let sisa = unit % UNIT_PER_NUSA;

    if sisa == 0 {
        return bulat.to_string();
    }

    let desimal = format!("{sisa:08}");
    let dipangkas = desimal.trim_end_matches('0');
    format!("{bulat},{dipangkas}")
}

#[cfg(test)]
mod uji_blok {
    use super::*;

    #[test]
    fn genesis_deterministik() {
        let a = Blok::buat_blok_genesis();
        let b = Blok::buat_blok_genesis();

        assert_eq!(a.hash, b.hash, "genesis harus identik pada setiap proses");
        assert_eq!(a.indeks, 0);
        assert_eq!(a.hash_sebelumnya, "0".repeat(64));
        assert!(a.apakah_memenuhi_kesulitan());
        assert_eq!(a.hash, a.hitung_ulang_hash());
    }

    #[test]
    fn hash_blok_mengikat_akar_transaksi() {
        let tanpa_tx = Blok::buat_blok_baru(1, "a".repeat(64), vec![], 3, 7, 1_700_000_000);
        let dengan_tx = Blok::buat_blok_baru(
            1,
            "a".repeat(64),
            vec![Transaksi::buat_hadiah(1, &"b".repeat(64), 100)],
            3,
            7,
            1_700_000_000,
        );

        assert_ne!(tanpa_tx.akar_transaksi, dengan_tx.akar_transaksi);
        assert_ne!(tanpa_tx.hash, dengan_tx.hash);
    }

    #[test]
    fn total_biaya_terjumlah_benar() {
        let blok = Blok::buat_blok_baru(
            2,
            "a".repeat(64),
            vec![
                Transaksi::buat_hadiah(1, &"b".repeat(64), 100),
                Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 10, 3, 1),
                Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 10, 4, 2),
            ],
            3,
            1,
            1_700_000_000,
        );

        assert_eq!(blok.total_biaya().expect("tidak meluap"), 7);
        assert_eq!(blok.jumlah_transfer(), 2);
        assert_eq!(blok.total_nilai_transfer(), 20);
        assert_eq!(blok.alamat_penambang(), Some("b".repeat(64).as_str()));
    }

    #[test]
    fn format_nusa_memangkas_nol() {
        assert_eq!(format_nusa(50 * UNIT_PER_NUSA), "50");
        assert_eq!(format_nusa(1), "0,00000001");
        assert_eq!(format_nusa(150_000_000), "1,5");
    }
}
