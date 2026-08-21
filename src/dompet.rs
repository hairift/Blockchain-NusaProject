use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use crate::galat::GalatBlockchain;
use crate::transaksi::Transaksi;

/// Representasi dompet digital kriptografi berbasis algoritma kurva eliptis Ed25519.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dompet {
    /// Kunci privat dalam bentuk heksadesimal (64 karakter)
    pub kunci_privat_hex: String,
    /// Kunci publik / Alamat dompet dalam bentuk heksadesimal (64 karakter)
    pub alamat_hex: String,
}

impl Dompet {
    /// Menghasilkan pasangan kunci dompet baru secara acak dan aman.
    pub fn buat_baru() -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();

        let kunci_privat_hex = hex::encode(signing_key.to_bytes());
        let alamat_hex = hex::encode(verifying_key.to_bytes());

        Self {
            kunci_privat_hex,
            alamat_hex,
        }
    }

    /// Memulihkan dompet dari kunci privat heksadesimal 32-byte (64 karakter hex).
    pub fn dari_kunci_privat_hex(hex_str: &str) -> Result<Self, GalatBlockchain> {
        let bytes = hex::decode(hex_str).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("Gagal membaca kunci privat hex: {}", e),
        })?;

        if bytes.len() != 32 {
            return Err(GalatBlockchain::FormatKunciTidakValid {
                pesan: "Panjang kunci privat harus tepat 32 byte (64 karakter hex)".to_string(),
            });
        }

        let mut byte_array = [0u8; 32];
        byte_array.copy_from_slice(&bytes);

        let signing_key = SigningKey::from_bytes(&byte_array);
        let verifying_key = signing_key.verifying_key();

        Ok(Self {
            kunci_privat_hex: hex_str.to_string(),
            alamat_hex: hex::encode(verifying_key.to_bytes()),
        })
    }

    /// Membubuhkan tanda tangan digital Ed25519 pada transaksi.
    pub fn tanda_tangani_transaksi(&self, transaksi: &mut Transaksi) -> Result<(), GalatBlockchain> {
        let bytes = hex::decode(&self.kunci_privat_hex).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("Kunci privat rusak: {}", e),
        })?;

        let mut byte_array = [0u8; 32];
        byte_array.copy_from_slice(&bytes);
        let signing_key = SigningKey::from_bytes(&byte_array);

        // Menghitung ulang hash kanonikal sebelum ditandatangani
        transaksi.hash = transaksi.hitung_ulang_hash();
        let hash_bytes = hex::decode(&transaksi.hash).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("Hash transaksi tidak dapat didekode: {}", e),
        })?;

        let signature = signing_key.sign(&hash_bytes);
        transaksi.tanda_tangan = Some(hex::encode(signature.to_bytes()));

        Ok(())
    }
}

/// Memverifikasi keabsahan tanda tangan digital Ed25519 pada sebuah transaksi.
pub fn verifikasi_tanda_tangan_transaksi(transaksi: &Transaksi) -> Result<bool, GalatBlockchain> {
    // Transaksi Coinbase tidak membutuhkan tanda tangan
    if transaksi.apakah_coinbase() {
        return Ok(true);
    }

    let signature_hex = match &transaksi.tanda_tangan {
        Some(s) => s,
        None => return Ok(false),
    };

    // Pastikan hash cocok dengan konten kanonikal
    if transaksi.hash != transaksi.hitung_ulang_hash() {
        return Ok(false);
    }

    let pubkey_bytes = hex::decode(&transaksi.pengirim).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
        pesan: format!("Format alamat pengirim bukan hex valid: {}", e),
    })?;

    if pubkey_bytes.len() != 32 {
        return Ok(false);
    }

    let mut pubkey_array = [0u8; 32];
    pubkey_array.copy_from_slice(&pubkey_bytes);

    let verifying_key = match VerifyingKey::from_bytes(&pubkey_array) {
        Ok(vk) => vk,
        Err(_) => return Ok(false),
    };

    let sig_bytes = hex::decode(signature_hex).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
        pesan: format!("Format tanda tangan bukan hex valid: {}", e),
    })?;

    if sig_bytes.len() != 64 {
        return Ok(false);
    }

    let mut sig_array = [0u8; 64];
    sig_array.copy_from_slice(&sig_bytes);
    let signature = Signature::from_bytes(&sig_array);

    let hash_bytes = hex::decode(&transaksi.hash).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
        pesan: format!("Format hash bukan hex valid: {}", e),
    })?;

    Ok(verifying_key.verify(&hash_bytes, &signature).is_ok())
}

#[cfg(test)]
mod uji_dompet {
    use super::*;

    #[test]
    fn uji_buat_dan_tanda_tangan() {
        let dompet = Dompet::buat_baru();
        assert_eq!(dompet.kunci_privat_hex.len(), 64);
        assert_eq!(dompet.alamat_hex.len(), 64);

        let mut tx = Transaksi::buat_transaksi_baru(
            dompet.alamat_hex.clone(),
            "penerima_bob".to_string(),
            75,
            2,
            1,
        );

        assert!(dompet.tanda_tangani_transaksi(&mut tx).is_ok());
        assert!(tx.tanda_tangan.is_some());

        let hasil_verifikasi = verifikasi_tanda_tangan_transaksi(&tx);
        assert!(hasil_verifikasi.is_ok());
        assert!(hasil_verifikasi.unwrap());
    }

    #[test]
    fn uji_tanda_tangan_palsu() {
        let dompet_alice = Dompet::buat_baru();
        let dompet_hacker = Dompet::buat_baru();

        let mut tx = Transaksi::buat_transaksi_baru(
            dompet_alice.alamat_hex.clone(), // Mengaku sebagai Alice
            "penerima_bob".to_string(),
            500,
            1,
            1,
        );

        // Hacker menandatangani dengan kunci privat miliknya sendiri
        assert!(dompet_hacker.tanda_tangani_transaksi(&mut tx).is_ok());

        let valid = verifikasi_tanda_tangan_transaksi(&tx).unwrap();
        assert!(!valid, "Tanda tangan hacker tidak boleh sah untuk alamat Alice!");
    }
}
