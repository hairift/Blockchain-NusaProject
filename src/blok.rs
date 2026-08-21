use serde::{Deserialize, Serialize};
use crate::kripto::{hitung_akar_transaksi, hitung_hash_sha256};
use crate::transaksi::Transaksi;

/// Header metadata dari sebuah blok dalam rantai data
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeaderBlok {
    /// Nomor urutan blok di dalam rantai (0 untuk Blok Genesis)
    pub indeks: u64,
    /// Waktu pembuatan blok dalam satuan detik Unix timestamp
    pub waktu_dibuat: i64,
    /// Sidik jari digital (hash) dari blok sebelumnya (64 karakter heksadesimal)
    pub hash_sebelumnya: String,
    /// Akar hash dari seluruh transaksi yang terangkum di dalam blok (Akar Merkle/Transaksi)
    pub akar_transaksi: String,
    /// Target tingkat kesulitan penambangan Proof-of-Work (jumlah awalan nol pada hash)
    pub tingkat_kesulitan: u32,
    /// Angka acak (nonce) penambangan yang memenuhi kriteria bukti kerja
    pub nonce: u64,
}

/// Struktur data satu unit Blok lengkap beserta transaksi yang termuat di dalamnya
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blok {
    /// Nomor urut indeks blok
    pub indeks: u64,
    /// Waktu pembuatan blok (Unix timestamp)
    pub waktu_dibuat: i64,
    /// Hash dari blok sebelumnya
    pub hash_sebelumnya: String,
    /// Akar gabungan hash seluruh transaksi di dalam blok
    pub akar_transaksi: String,
    /// Target tingkat kesulitan penambangan Proof of Work
    pub tingkat_kesulitan: u32,
    /// Angka acak (nonce) hasil penambangan
    pub nonce: u64,
    /// Sidik jari digital (hash SHA-256) unik dari blok ini
    pub hash: String,
    /// Kumpulan transaksi yang dicatat dan divalidasi dalam blok ini
    pub daftar_transaksi: Vec<Transaksi>,
}

impl Blok {
    /// Menghasilkan format string kanonikal dari metadata blok sebelum di-hash.
    pub fn string_kanonikal(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}",
            self.indeks,
            self.waktu_dibuat,
            self.hash_sebelumnya,
            self.akar_transaksi,
            self.tingkat_kesulitan,
            self.nonce
        )
    }

    /// Menghitung ulang nilai hash SHA-256 dari string kanonikal blok.
    pub fn hitung_ulang_hash(&self) -> String {
        hitung_hash_sha256(self.string_kanonikal().as_bytes())
    }

    /// Membangun blok baru dengan daftar transaksi dan menghitung hash otomatis.
    pub fn buat_blok_baru(
        indeks: u64,
        hash_sebelumnya: String,
        daftar_transaksi: Vec<Transaksi>,
        tingkat_kesulitan: u32,
        nonce: u64,
        waktu_dibuat: i64,
    ) -> Self {
        let mut daftar_hash = Vec::new();
        for tx in &daftar_transaksi {
            daftar_hash.push(tx.hash.clone());
        }
        let akar_transaksi = hitung_akar_transaksi(&daftar_hash);

        let string_data = format!(
            "{}:{}:{}:{}:{}:{}",
            indeks, waktu_dibuat, hash_sebelumnya, akar_transaksi, tingkat_kesulitan, nonce
        );
        let hash = hitung_hash_sha256(string_data.as_bytes());

        Self {
            indeks,
            waktu_dibuat,
            hash_sebelumnya,
            akar_transaksi,
            tingkat_kesulitan,
            nonce,
            hash,
            daftar_transaksi,
        }
    }

    /// Membangun Blok Genesis (blok pembuka awal dengan parameter deterministik).
    pub fn buat_blok_genesis() -> Self {
        let indeks = 0;
        let waktu_dibuat = 1700000000;
        let hash_sebelumnya = "0".repeat(64);
        let tingkat_kesulitan = 2;
        let akar_transaksi = hitung_akar_transaksi(&[]);
        let target_awalan = "0".repeat(tingkat_kesulitan as usize);

        let mut nonce = 0;
        loop {
            let string_data = format!(
                "{}:{}:{}:{}:{}:{}",
                indeks, waktu_dibuat, hash_sebelumnya, akar_transaksi, tingkat_kesulitan, nonce
            );
            let hash = hitung_hash_sha256(string_data.as_bytes());
            if hash.starts_with(&target_awalan) {
                return Self {
                    indeks,
                    waktu_dibuat,
                    hash_sebelumnya,
                    akar_transaksi,
                    tingkat_kesulitan,
                    nonce,
                    hash,
                    daftar_transaksi: vec![],
                };
            }
            nonce += 1;
        }
    }

    /// Memeriksa apakah hash blok ini memenuhi target tingkat kesulitan Proof-of-Work.
    pub fn apakah_memenuhi_kesulitan(&self) -> bool {
        let awalan_target = "0".repeat(self.tingkat_kesulitan as usize);
        self.hash.starts_with(&awalan_target)
    }
}

#[cfg(test)]
mod uji_blok {
    use super::*;

    #[test]
    fn uji_blok_genesis() {
        let genesis = Blok::buat_blok_genesis();
        assert_eq!(genesis.indeks, 0);
        assert_eq!(genesis.hash_sebelumnya, "0".repeat(64));
        assert_eq!(genesis.hash, genesis.hitung_ulang_hash());
        assert!(genesis.apakah_memenuhi_kesulitan());
    }

    #[test]
    fn uji_blok_baru_hashing() {
        let blok = Blok::buat_blok_baru(
            1,
            "0000abc...".to_string(),
            vec![],
            2,
            500,
            1700000100,
        );
        assert_eq!(blok.indeks, 1);
        assert_eq!(blok.hash, blok.hitung_ulang_hash());
    }
}
