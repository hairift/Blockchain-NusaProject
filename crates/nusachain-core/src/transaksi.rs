//! Model transaksi NusaChain.
//!
//! Sebuah transaksi selalu merupakan salah satu dari empat jenis. Alih-alih
//! memakai string ajaib seperti `"COINBASE"` pada field pengirim, jenis
//! transaksi dibuat eksplisit sebagai enum. Dengan begitu aturan validasi tidak
//! lagi bergantung pada perbandingan string yang mudah salah ketik.
//!
//! | Jenis | Pengirim | Ditandatangani | Boleh muncul di |
//! | --- | --- | --- | --- |
//! | [`JenisTransaksi::Transfer`] | alamat Ed25519 | ya | semua blok |
//! | [`JenisTransaksi::HadiahPenambang`] | kosong | tidak | semua blok (wajib indeks 0) |
//! | [`JenisTransaksi::Faucet`] | kosong | tidak | semua blok, dibuat node |
//! | [`JenisTransaksi::Genesis`] | kosong | tidak | hanya blok #0 |

use serde::{Deserialize, Serialize};

use crate::encoding::encode_transaksi_untuk_hash;
use crate::galat::GalatBlockchain;
use crate::kripto::hitung_hash_sha256;

/// Panjang alamat Ed25519 dalam karakter heksadesimal (32 byte).
pub const PANJANG_ALAMAT: usize = 64;

/// Memeriksa apakah sebuah string berbentuk alamat Ed25519 yang sah.
///
/// Alamat NusaChain adalah kunci publik Ed25519 32 byte yang ditulis sebagai
/// 64 karakter heksadesimal huruf kecil.
pub fn apakah_alamat_valid(alamat: &str) -> bool {
    alamat.len() == PANJANG_ALAMAT
        && alamat
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Jenis transaksi yang dikenali protokol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JenisTransaksi {
    /// Perpindahan nilai antar dua dompet, wajib bertanda tangan.
    Transfer,
    /// Hadiah blok untuk penambang.
    HadiahPenambang,
    /// Penerbitan koin uji coba melalui faucet testnet.
    Faucet,
    /// Alokasi awal pada blok genesis.
    Genesis,
}

impl JenisTransaksi {
    /// Kode biner yang dipakai pada encoding kanonikal.
    pub fn kode(self) -> u8 {
        match self {
            Self::Transfer => 0,
            Self::HadiahPenambang => 1,
            Self::Faucet => 2,
            Self::Genesis => 3,
        }
    }

    /// Mengubah kode biner kembali menjadi jenis transaksi.
    pub fn dari_kode(kode: u8) -> Option<Self> {
        match kode {
            0 => Some(Self::Transfer),
            1 => Some(Self::HadiahPenambang),
            2 => Some(Self::Faucet),
            3 => Some(Self::Genesis),
            _ => None,
        }
    }

    /// Label berbahasa Indonesia untuk ditampilkan pada antarmuka.
    pub fn label(self) -> &'static str {
        match self {
            Self::Transfer => "Transfer",
            Self::HadiahPenambang => "Hadiah Penambang",
            Self::Faucet => "Faucet Testnet",
            Self::Genesis => "Alokasi Genesis",
        }
    }

    /// `true` bila transaksi ini menerbitkan koin baru tanpa mengurangi saldo
    /// pihak lain.
    pub fn adalah_penerbitan(self) -> bool {
        !matches!(self, Self::Transfer)
    }
}

/// Satu transaksi pada NusaChain.
///
/// Nilai `jumlah` dan `biaya_transaksi` selalu dinyatakan dalam satuan terkecil
/// (1 NUSA = 100.000.000 unit) dan bertipe bilangan bulat. Protokol tidak pernah
/// memakai bilangan pecahan untuk nilai token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaksi {
    /// Jenis transaksi.
    pub jenis: JenisTransaksi,
    /// Alamat pengirim (64 karakter heksadesimal) atau string kosong untuk
    /// transaksi penerbitan.
    pub pengirim: String,
    /// Alamat penerima (64 karakter heksadesimal).
    pub penerima: String,
    /// Nilai yang dipindahkan, dalam satuan terkecil.
    pub jumlah: u64,
    /// Biaya transaksi untuk penambang, dalam satuan terkecil.
    pub biaya_transaksi: u64,
    /// Nomor urut transaksi keluar milik pengirim (mulai dari 1).
    pub nonce: u64,
    /// Tanda tangan Ed25519 atas hash transaksi (128 karakter heksadesimal).
    pub tanda_tangan: Option<String>,
    /// Identitas transaksi: SHA-256 atas encoding kanonikal tanpa tanda tangan.
    pub hash: String,
}

impl Transaksi {
    /// Membuat transaksi transfer yang belum ditandatangani.
    pub fn buat_transfer(
        pengirim: String,
        penerima: String,
        jumlah: u64,
        biaya_transaksi: u64,
        nonce: u64,
    ) -> Self {
        Self::susun(
            JenisTransaksi::Transfer,
            pengirim,
            penerima,
            jumlah,
            biaya_transaksi,
            nonce,
        )
    }

    /// Membuat transaksi hadiah blok untuk penambang.
    ///
    /// Field `nonce` dipakai sebagai **pembeda unik** dan diisi tinggi blok.
    /// Tanpa pembeda ini, dua blok yang menambang hadiah dengan jumlah dan
    /// penerima sama akan menghasilkan transaksi dengan hash identik, sehingga
    /// indeks transaksi menyimpan satu catatan untuk banyak blok.
    pub fn buat_hadiah(tinggi: u64, penerima: &str, jumlah: u64) -> Self {
        Self::susun(
            JenisTransaksi::HadiahPenambang,
            String::new(),
            penerima.to_string(),
            jumlah,
            0,
            tinggi,
        )
    }

    /// Membuat transaksi penerbitan koin dari faucet testnet.
    ///
    /// Seperti hadiah blok, `nonce` diisi pembeda unik: stempel waktu klaim.
    /// Jeda 60 detik antar klaim menjamin nilainya selalu berbeda.
    pub fn buat_faucet(penerima: &str, jumlah: u64, waktu: i64) -> Self {
        Self::susun(
            JenisTransaksi::Faucet,
            String::new(),
            penerima.to_string(),
            jumlah,
            0,
            waktu.max(1) as u64,
        )
    }

    /// Membuat transaksi alokasi genesis.
    pub fn buat_genesis(penerima: &str, jumlah: u64) -> Self {
        Self::susun(
            JenisTransaksi::Genesis,
            String::new(),
            penerima.to_string(),
            jumlah,
            0,
            0,
        )
    }

    fn susun(
        jenis: JenisTransaksi,
        pengirim: String,
        penerima: String,
        jumlah: u64,
        biaya_transaksi: u64,
        nonce: u64,
    ) -> Self {
        let mut transaksi = Self {
            jenis,
            pengirim,
            penerima,
            jumlah,
            biaya_transaksi,
            nonce,
            tanda_tangan: None,
            hash: String::new(),
        };
        transaksi.hash = transaksi.hitung_ulang_hash();
        transaksi
    }

    /// Menghitung ulang identitas transaksi dari isi kanonikalnya.
    ///
    /// Tanda tangan tidak ikut dihitung agar penandatanganan tidak melingkar.
    pub fn hitung_ulang_hash(&self) -> String {
        hitung_hash_sha256(&encode_transaksi_untuk_hash(self))
    }

    /// `true` bila transaksi ini adalah hadiah penambang.
    pub fn apakah_coinbase(&self) -> bool {
        self.jenis == JenisTransaksi::HadiahPenambang
    }

    /// `true` bila transaksi wajib memiliki tanda tangan digital.
    pub fn perlu_tanda_tangan(&self) -> bool {
        self.jenis == JenisTransaksi::Transfer
    }

    /// Total nilai yang harus didebit dari pengirim (jumlah + biaya).
    ///
    /// Mengembalikan galat bila penjumlahan meluap, bukan nilai jenuh.
    pub fn total_debit(&self) -> Result<u64, GalatBlockchain> {
        self.jumlah
            .checked_add(self.biaya_transaksi)
            .ok_or_else(|| GalatBlockchain::AritmatikaTidakValid {
                konteks: format!("total debit transaksi {}", self.hash),
            })
    }

    /// Memvalidasi bentuk transaksi tanpa melihat status buku besar.
    ///
    /// Pemeriksaan ini murni struktural: panjang alamat, konsistensi jenis
    /// transaksi, dan kewajaran nilai. Validasi terhadap saldo serta nonce akun
    /// dilakukan oleh [`crate::status::StatusBukuBesar`].
    pub fn validasi_bentuk(&self) -> Result<(), GalatBlockchain> {
        let galat = |alasan: &str| GalatBlockchain::TransaksiTidakSah {
            hash_transaksi: self.hash.clone(),
            alasan: alasan.to_string(),
        };

        if !apakah_alamat_valid(&self.penerima) {
            return Err(galat(
                "alamat penerima bukan 64 karakter heksadesimal huruf kecil",
            ));
        }

        if self.jumlah == 0 {
            return Err(galat("jumlah transfer tidak boleh nol"));
        }

        if self.perlu_tanda_tangan() {
            if !apakah_alamat_valid(&self.pengirim) {
                return Err(galat(
                    "alamat pengirim bukan 64 karakter heksadesimal huruf kecil",
                ));
            }
            if self.nonce == 0 {
                return Err(galat("nonce transaksi transfer dimulai dari 1"));
            }
        } else {
            if !self.pengirim.is_empty() {
                return Err(galat("transaksi penerbitan tidak boleh memiliki pengirim"));
            }
            if self.biaya_transaksi != 0 {
                return Err(galat("transaksi penerbitan tidak boleh memiliki biaya"));
            }
            if self.nonce == 0 {
                return Err(galat(
                    "transaksi penerbitan wajib memiliki pembeda unik pada field nonce",
                ));
            }
        }

        if let Some(tanda_tangan) = &self.tanda_tangan {
            if tanda_tangan.len() != 128 {
                return Err(galat(
                    "panjang tanda tangan harus 128 karakter heksadesimal",
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod uji_transaksi {
    use super::*;

    fn alamat(karakter: char) -> String {
        karakter.to_string().repeat(PANJANG_ALAMAT)
    }

    #[test]
    fn hash_deterministik_dan_stabil() {
        let transaksi = Transaksi::buat_transfer(alamat('a'), alamat('b'), 100, 5, 1);
        assert_eq!(transaksi.hash, transaksi.hitung_ulang_hash());
        assert_eq!(transaksi.hash.len(), 64);
    }

    #[test]
    fn hash_berubah_bila_jumlah_berubah() {
        let a = Transaksi::buat_transfer(alamat('a'), alamat('b'), 100, 5, 1);
        let b = Transaksi::buat_transfer(alamat('a'), alamat('b'), 101, 5, 1);
        assert_ne!(a.hash, b.hash);
    }

    #[test]
    fn hash_tidak_berubah_setelah_ditandatangani() {
        use crate::dompet::Dompet;

        let dompet = Dompet::buat_baru();
        let mut transaksi = Transaksi::buat_transfer(dompet.alamat_hex(), alamat('b'), 10, 1, 1);
        let hash_awal = transaksi.hash.clone();

        dompet
            .tanda_tangani(&mut transaksi)
            .expect("penandatanganan berhasil");

        assert_eq!(
            hash_awal, transaksi.hash,
            "hash transaksi harus tetap walau tanda tangan ditambahkan"
        );
    }

    #[test]
    fn validasi_bentuk_menolak_alamat_pendek() {
        let transaksi = Transaksi::buat_transfer("abc".to_string(), alamat('b'), 1, 0, 1);
        assert!(transaksi.validasi_bentuk().is_err());
    }

    #[test]
    fn validasi_bentuk_menolak_jumlah_nol() {
        let transaksi = Transaksi::buat_transfer(alamat('a'), alamat('b'), 0, 0, 1);
        assert!(transaksi.validasi_bentuk().is_err());
    }

    #[test]
    fn validasi_bentuk_menolak_nonce_nol_pada_transfer() {
        let transaksi = Transaksi::buat_transfer(alamat('a'), alamat('b'), 1, 0, 0);
        assert!(transaksi.validasi_bentuk().is_err());
    }

    #[test]
    fn validasi_bentuk_menerima_transaksi_sah() {
        let transaksi = Transaksi::buat_transfer(alamat('a'), alamat('b'), 1, 10, 1);
        assert!(transaksi.validasi_bentuk().is_ok());
    }

    #[test]
    fn total_debit_melaporkan_luapan() {
        let transaksi = Transaksi::buat_transfer(alamat('a'), alamat('b'), u64::MAX, 1, 1);
        assert!(transaksi.total_debit().is_err());
    }

    #[test]
    fn transaksi_hadiah_bukan_transfer() {
        let hadiah = Transaksi::buat_hadiah(1, &alamat('c'), 50);
        assert!(hadiah.apakah_coinbase());
        assert!(!hadiah.perlu_tanda_tangan());
        assert!(hadiah.jenis.adalah_penerbitan());
    }
}
