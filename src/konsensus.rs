use crate::blok::Blok;
use crate::kripto::{hitung_akar_transaksi, hitung_hash_sha256};
use crate::transaksi::Transaksi;

/// Mesin konsensus penambangan Proof-of-Work untuk NusaChain.
pub struct MesinKonsensus;

impl MesinKonsensus {
    /// Melakukan proses penambangan (*mining*) blok baru dengan mencari angka `nonce`
    /// sedemikian rupa sehingga hash SHA-256 yang dihasilkan diawali sejumlah $N$ nol (`tingkat_kesulitan`).
    ///
    /// # Parameter
    /// * `indeks` - Nomor urut blok baru yang ditambang.
    /// * `hash_sebelumnya` - Hash dari blok pucuk (*tip*) rantai saat ini.
    /// * `daftar_transaksi` - Kumpulan transaksi yang akan dimasukkan ke dalam blok.
    /// * `tingkat_kesulitan` - Jumlah karakter nol yang diwajibkan di awal hash.
    /// * `waktu_dibuat` - Timestamp Unix detik saat penambangan dimulai.
    pub fn tambang_blok(
        indeks: u64,
        hash_sebelumnya: String,
        daftar_transaksi: Vec<Transaksi>,
        tingkat_kesulitan: u32,
        waktu_dibuat: i64,
    ) -> Blok {
        let mut daftar_hash = Vec::new();
        for tx in &daftar_transaksi {
            daftar_hash.push(tx.hash.clone());
        }
        let akar_transaksi = hitung_akar_transaksi(&daftar_hash);

        let target_awalan = "0".repeat(tingkat_kesulitan as usize);
        let mut nonce: u64 = 0;

        loop {
            let string_data = format!(
                "{}:{}:{}:{}:{}:{}",
                indeks, waktu_dibuat, hash_sebelumnya, akar_transaksi, tingkat_kesulitan, nonce
            );
            let hash = hitung_hash_sha256(string_data.as_bytes());

            if hash.starts_with(&target_awalan) {
                return Blok {
                    indeks,
                    waktu_dibuat,
                    hash_sebelumnya,
                    akar_transaksi,
                    tingkat_kesulitan,
                    nonce,
                    hash,
                    daftar_transaksi,
                };
            }

            nonce = nonce.wrapping_add(1);
        }
    }

    /// Memverifikasi apakah sebuah blok memenuhi kriteria bukti kerja (Proof of Work).
    pub fn verifikasi_bukti_kerja(blok: &Blok) -> bool {
        let target_awalan = "0".repeat(blok.tingkat_kesulitan as usize);
        
        // 1. Verifikasi integritas hash
        if blok.hash != blok.hitung_ulang_hash() {
            return false;
        }

        // 2. Verifikasi target awalan nol
        blok.hash.starts_with(&target_awalan)
    }
}

#[cfg(test)]
mod uji_konsensus {
    use super::*;

    #[test]
    fn uji_penambangan_blok_berhasil() {
        let blok_tambang = MesinKonsensus::tambang_blok(
            1,
            "0000000000000000000000000000000000000000000000000000000000000000".to_string(),
            vec![],
            2, // Kesulitan 2 (awalan "00")
            1700000010,
        );

        assert!(blok_tambang.hash.starts_with("00"));
        assert!(MesinKonsensus::verifikasi_bukti_kerja(&blok_tambang));
    }
}
