use serde::{Deserialize, Serialize};
use crate::kripto::hitung_hash_sha256;

/// Representasi transaksi transfer nilai koin Nusa dalam blockchain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaksi {
    /// Alamat pengirim (Kunci Publik Hex 64 karakter) atau "COINBASE" untuk hadiah penambang
    pub pengirim: String,
    /// Alamat penerima koin (Kunci Publik Hex 64 karakter)
    pub penerima: String,
    /// Jumlah koin yang ditransfer (dalam satuan terkecil Nusa)
    pub jumlah: u64,
    /// Biaya transaksi (gas fee) yang diberikan kepada penambang
    pub biaya_transaksi: u64,
    /// Nomor urut transaksi dari pengirim untuk mencegah serangan pengulangan (Replay Attack)
    pub nonce: u64,
    /// Tanda tangan digital Ed25519 (128 karakter heksadesimal)
    pub tanda_tangan: Option<String>,
    /// Identitas unik transaksi (Hash SHA-256 dari data kanonikal)
    pub hash: String,
}

impl Transaksi {
    /// Membuat transaksi baru tanpa tanda tangan (tanda tangan dibubuhkan oleh dompet).
    pub fn buat_transaksi_baru(
        pengirim: String,
        penerima: String,
        jumlah: u64,
        biaya_transaksi: u64,
        nonce: u64,
    ) -> Self {
        let string_data = format!("{}:{}:{}:{}:{}", pengirim, penerima, jumlah, biaya_transaksi, nonce);
        let hash = hitung_hash_sha256(string_data.as_bytes());

        Self {
            pengirim,
            penerima,
            jumlah,
            biaya_transaksi,
            nonce,
            tanda_tangan: None,
            hash,
        }
    }

    /// Membuat transaksi hadiah penambang (Coinbase Transaction).
    /// Transaksi Coinbase tidak membutuhkan tanda tangan digital dan pengirimnya bertuliskan "COINBASE".
    pub fn buat_transaksi_coinbase(penerima: &str, jumlah_hadiah: u64) -> Self {
        let pengirim = "COINBASE".to_string();
        let string_data = format!("{}:{}:{}:{}:{}", pengirim, penerima, jumlah_hadiah, 0, 0);
        let hash = hitung_hash_sha256(string_data.as_bytes());

        Self {
            pengirim,
            penerima: penerima.to_string(),
            jumlah: jumlah_hadiah,
            biaya_transaksi: 0,
            nonce: 0,
            tanda_tangan: None,
            hash,
        }
    }

    /// Menghasilkan format string data kanonikal sebelum di-hash dan ditandatangani.
    pub fn string_kanonikal(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            self.pengirim, self.penerima, self.jumlah, self.biaya_transaksi, self.nonce
        )
    }

    /// Menghitung ulang hash kanonikal dari isi transaksi.
    pub fn hitung_ulang_hash(&self) -> String {
        hitung_hash_sha256(self.string_kanonikal().as_bytes())
    }

    /// Memeriksa apakah transaksi ini merupakan transaksi hadiah penambangan (Coinbase).
    pub fn apakah_coinbase(&self) -> bool {
        self.pengirim == "COINBASE"
    }
}

#[cfg(test)]
mod uji_transaksi {
    use super::*;

    #[test]
    fn uji_pembuatan_transaksi_kanonikal() {
        let tx = Transaksi::buat_transaksi_baru(
            "alamat_alice".to_string(),
            "alamat_bob".to_string(),
            100,
            5,
            1,
        );
        assert_eq!(tx.string_kanonikal(), "alamat_alice:alamat_bob:100:5:1");
        assert_eq!(tx.hash, tx.hitung_ulang_hash());
        assert!(!tx.apakah_coinbase());
    }

    #[test]
    fn uji_transaksi_coinbase() {
        let cb = Transaksi::buat_transaksi_coinbase("alamat_miner", 50);
        assert!(cb.apakah_coinbase());
        assert_eq!(cb.jumlah, 50);
        assert_eq!(cb.biaya_transaksi, 0);
    }
}
