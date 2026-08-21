use sha2::{Digest, Sha256};

/// Menghitung sidik jari digital (hash) SHA-256 dari sebuah potongan byte data.
///
/// # Parameter
/// * `data` - Potongan byte yang akan di-hash.
///
/// # Nilai Kembalian
/// String heksadesimal 64 karakter hasil kalkulasi SHA-256.
pub fn hitung_hash_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let hasil = hasher.finalize();
    hex::encode(hasil)
}

/// Menghitung akar hash (*Merkle Root / Transaction Root*) gabungan dari daftar hash transaksi.
/// Jika daftar kosong, menghasilkan hash dari string kosong.
///
/// # Parameter
/// * `daftar_hash` - Daftar string hash dari setiap transaksi di dalam blok.
pub fn hitung_akar_transaksi(daftar_hash: &[String]) -> String {
    if daftar_hash.is_empty() {
        return hitung_hash_sha256(b"");
    }

    let mut gabungan = String::new();
    for h in daftar_hash {
        gabungan.push_str(h);
    }

    hitung_hash_sha256(gabungan.as_bytes())
}

#[cfg(test)]
mod uji_kripto {
    use super::*;

    #[test]
    fn uji_hitung_hash_sha256() {
        let input = "NusaChain".as_bytes();
        let hash = hitung_hash_sha256(input);
        assert_eq!(hash.len(), 64);
        assert_eq!(
            hash,
            "91b287f2b1c2ee744a61b4d3b54d367bfa94fb9d99376aeac0b0813601aca315"
        );
    }

    #[test]
    fn uji_akar_transaksi_kosong() {
        let hash_kosong = hitung_akar_transaksi(&[]);
        assert_eq!(
            hash_kosong,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
