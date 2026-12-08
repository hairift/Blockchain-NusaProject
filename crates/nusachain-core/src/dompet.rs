//! Dompet Ed25519 dan verifikasi tanda tangan transaksi.
//!
//! # Prinsip keamanan
//!
//! * Kunci privat **tidak** pernah diserialisasi. `Dompet` sengaja tidak
//!   mengimplementasikan `Serialize` agar kunci tidak bisa bocor ke respons HTTP
//!   atau log secara tidak sengaja.
//! * Implementasi `Debug` disensor sehingga `{:?}` pada dompet tidak mencetak
//!   kunci privat.
//! * Pembuatan kunci memakai `OsRng` (CSPRNG sistem operasi), bukan PRNG biasa.
//! * Verifikasi tanda tangan selalu memeriksa ulang hash transaksi lebih dulu,
//!   sehingga penyerang tidak bisa mengganti isi transaksi lalu mempertahankan
//!   tanda tangan lama.

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;

use crate::galat::GalatBlockchain;
use crate::transaksi::Transaksi;

/// Panjang kunci privat Ed25519 dalam byte.
pub const PANJANG_KUNCI_PRIVAT: usize = 32;

/// Dompet NusaChain berbasis Ed25519.
///
/// Dompet menyimpan `SigningKey` di memori dan hanya dapat ditandatangani
/// melalui metode di tipe ini. Alamat dompet adalah kunci publik 32 byte dalam
/// bentuk heksadesimal.
#[derive(Clone)]
pub struct Dompet {
    kunci: SigningKey,
}

impl Dompet {
    /// Menghasilkan dompet baru dengan sumber acak kriptografis sistem.
    pub fn buat_baru() -> Self {
        Self {
            kunci: SigningKey::generate(&mut OsRng),
        }
    }

    /// Memulihkan dompet dari kunci privat 32 byte.
    pub fn dari_kunci_privat(bytes: &[u8; PANJANG_KUNCI_PRIVAT]) -> Self {
        Self {
            kunci: SigningKey::from_bytes(bytes),
        }
    }

    /// Memulihkan dompet dari kunci privat heksadesimal 64 karakter.
    pub fn dari_kunci_privat_hex(hex_str: &str) -> Result<Self, GalatBlockchain> {
        let bytes = hex::decode(hex_str).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("kunci privat bukan heksadesimal valid: {e}"),
        })?;

        if bytes.len() != PANJANG_KUNCI_PRIVAT {
            return Err(GalatBlockchain::FormatKunciTidakValid {
                pesan: format!(
                    "panjang kunci privat harus {PANJANG_KUNCI_PRIVAT} byte, ditemukan {} byte",
                    bytes.len()
                ),
            });
        }

        let mut larik = [0u8; PANJANG_KUNCI_PRIVAT];
        larik.copy_from_slice(&bytes);
        Ok(Self::dari_kunci_privat(&larik))
    }

    /// Alamat publik dompet (64 karakter heksadesimal).
    pub fn alamat_hex(&self) -> String {
        hex::encode(self.kunci.verifying_key().to_bytes())
    }

    /// Kunci privat dalam bentuk heksadesimal.
    ///
    /// **Peringatan:** hanya untuk keperluan ekspor cadangan di sisi klien.
    /// Jangan pernah mengirim nilai ini ke server atau menuliskannya ke log.
    pub fn kunci_privat_hex(&self) -> String {
        hex::encode(self.kunci.to_bytes())
    }

    /// Membubuhkan tanda tangan Ed25519 atas hash transaksi.
    ///
    /// Hash transaksi dihitung ulang terlebih dahulu agar tanda tangan selalu
    /// mengikat isi transaksi yang sebenarnya.
    pub fn tanda_tangani(&self, transaksi: &mut Transaksi) -> Result<(), GalatBlockchain> {
        transaksi.hash = transaksi.hitung_ulang_hash();
        let tanda_tangan = self.tanda_tangani_hash(&transaksi.hash)?;
        transaksi.tanda_tangan = Some(tanda_tangan);
        Ok(())
    }

    /// Menandatangani sebuah hash heksadesimal dan mengembalikan tanda tangan
    /// dalam bentuk heksadesimal 128 karakter.
    pub fn tanda_tangani_hash(&self, hash_hex: &str) -> Result<String, GalatBlockchain> {
        let hash_bytes =
            hex::decode(hash_hex).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
                pesan: format!("hash transaksi bukan heksadesimal valid: {e}"),
            })?;

        let tanda_tangan: Signature = self.kunci.sign(&hash_bytes);
        Ok(hex::encode(tanda_tangan.to_bytes()))
    }
}

impl fmt::Debug for Dompet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Kunci privat sengaja tidak ditampilkan.
        f.debug_struct("Dompet")
            .field("alamat_hex", &self.alamat_hex())
            .field("kunci_privat_hex", &"<disensor>")
            .finish()
    }
}

/// Memverifikasi keabsahan tanda tangan Ed25519 pada sebuah transaksi.
///
/// Mengembalikan `Ok(true)` bila tanda tangan sah, `Ok(false)` bila tidak sah,
/// dan `Err` bila format datanya rusak (misalnya alamat bukan heksadesimal).
pub fn verifikasi_tanda_tangan_transaksi(transaksi: &Transaksi) -> Result<bool, GalatBlockchain> {
    if !transaksi.perlu_tanda_tangan() {
        return Ok(true);
    }

    let tanda_tangan_hex = match &transaksi.tanda_tangan {
        Some(nilai) => nilai,
        None => return Ok(false),
    };

    // Hash harus konsisten dengan isi transaksi sebelum tanda tangan diperiksa.
    if transaksi.hash != transaksi.hitung_ulang_hash() {
        return Ok(false);
    }

    let kunci_publik =
        hex::decode(&transaksi.pengirim).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("alamat pengirim bukan heksadesimal valid: {e}"),
        })?;

    if kunci_publik.len() != 32 {
        return Ok(false);
    }

    let mut larik_kunci = [0u8; 32];
    larik_kunci.copy_from_slice(&kunci_publik);

    let verifying_key = match VerifyingKey::from_bytes(&larik_kunci) {
        Ok(kunci) => kunci,
        Err(_) => return Ok(false),
    };

    let tanda_tangan =
        hex::decode(tanda_tangan_hex).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("tanda tangan bukan heksadesimal valid: {e}"),
        })?;

    if tanda_tangan.len() != 64 {
        return Ok(false);
    }

    let mut larik_tanda_tangan = [0u8; 64];
    larik_tanda_tangan.copy_from_slice(&tanda_tangan);

    let hash =
        hex::decode(&transaksi.hash).map_err(|e| GalatBlockchain::FormatKunciTidakValid {
            pesan: format!("hash transaksi bukan heksadesimal valid: {e}"),
        })?;

    let signature = Signature::from_bytes(&larik_tanda_tangan);
    Ok(verifying_key.verify(&hash, &signature).is_ok())
}

#[cfg(test)]
mod uji_dompet {
    use super::*;

    #[test]
    fn dompet_baru_memiliki_alamat_64_karakter() {
        let dompet = Dompet::buat_baru();
        assert_eq!(dompet.alamat_hex().len(), 64);
        assert_eq!(dompet.kunci_privat_hex().len(), 64);
    }

    #[test]
    fn tanda_tangan_valid_dan_hash_stabil() {
        let dompet = Dompet::buat_baru();
        let mut transaksi = Transaksi::buat_transfer(dompet.alamat_hex(), "b".repeat(64), 75, 2, 1);
        let hash_sebelum = transaksi.hash.clone();

        dompet.tanda_tangani(&mut transaksi).expect("tanda tangan");

        assert_eq!(transaksi.hash, hash_sebelum);
        assert!(transaksi.tanda_tangan.is_some());
        assert!(verifikasi_tanda_tangan_transaksi(&transaksi).expect("format valid"));
    }

    #[test]
    fn tanda_tangan_pihak_lain_ditolak() {
        let alice = Dompet::buat_baru();
        let penyerang = Dompet::buat_baru();

        let mut transaksi = Transaksi::buat_transfer(alice.alamat_hex(), "b".repeat(64), 500, 1, 1);
        penyerang
            .tanda_tangani(&mut transaksi)
            .expect("tanda tangan");

        assert!(!verifikasi_tanda_tangan_transaksi(&transaksi).expect("format valid"));
    }

    #[test]
    fn isi_transaksi_yang_diubah_membatalkan_tanda_tangan() {
        let dompet = Dompet::buat_baru();
        let mut transaksi = Transaksi::buat_transfer(dompet.alamat_hex(), "b".repeat(64), 10, 1, 1);
        dompet.tanda_tangani(&mut transaksi).expect("tanda tangan");

        // Penyerang memperbesar jumlah transfer tanpa menandatangani ulang.
        transaksi.jumlah = 1_000_000;

        assert!(!verifikasi_tanda_tangan_transaksi(&transaksi).expect("format valid"));
    }

    #[test]
    fn pemulihan_dari_kunci_privat_menghasilkan_alamat_sama() {
        let dompet = Dompet::buat_baru();
        let hex = dompet.kunci_privat_hex();
        let pulih = Dompet::dari_kunci_privat_hex(&hex).expect("pemulihan berhasil");

        assert_eq!(pulih.alamat_hex(), dompet.alamat_hex());
    }

    #[test]
    fn kunci_privat_dengan_panjang_salah_ditolak() {
        assert!(Dompet::dari_kunci_privat_hex("abcd").is_err());
        assert!(Dompet::dari_kunci_privat_hex("zz").is_err());
    }

    #[test]
    fn debug_tidak_mencetak_kunci_privat() {
        let dompet = Dompet::buat_baru();
        let teks = format!("{dompet:?}");
        assert!(teks.contains("<disensor>"));
        assert!(!teks.contains(&dompet.kunci_privat_hex()));
    }

    #[test]
    fn transaksi_tanpa_tanda_tangan_ditolak() {
        let dompet = Dompet::buat_baru();
        let transaksi = Transaksi::buat_transfer(dompet.alamat_hex(), "b".repeat(64), 10, 1, 1);

        assert!(!verifikasi_tanda_tangan_transaksi(&transaksi).expect("format valid"));
    }
}
