//! Objek transfer data (DTO) untuk parameter dan respons API.

use serde::{Deserialize, Serialize};

/// Batas maksimum item per halaman.
pub const PER_HALAMAN_MAKSIMUM: usize = 100;

/// Parameter paginasi standar.
#[derive(Debug, Clone, Deserialize)]
pub struct ParamsHalaman {
    /// Halaman yang diminta (berbasis 1).
    #[serde(default = "halaman_bawaan")]
    pub halaman: usize,
    /// Jumlah item per halaman.
    #[serde(default = "per_halaman_bawaan")]
    pub per_halaman: usize,
}

fn halaman_bawaan() -> usize {
    1
}

fn per_halaman_bawaan() -> usize {
    20
}

impl Default for ParamsHalaman {
    fn default() -> Self {
        Self {
            halaman: 1,
            per_halaman: 20,
        }
    }
}

impl ParamsHalaman {
    /// Menormalkan nilai agar selalu berada pada rentang yang aman.
    pub fn normalisasi(&self) -> Self {
        Self {
            halaman: self.halaman.max(1),
            per_halaman: self.per_halaman.clamp(1, PER_HALAMAN_MAKSIMUM),
        }
    }

    /// Offset awal untuk query berbasis indeks.
    pub fn offset(&self) -> usize {
        let normal = self.normalisasi();
        (normal.halaman - 1) * normal.per_halaman
    }
}

/// Parameter untuk grafik aktivitas.
#[derive(Debug, Clone, Deserialize)]
pub struct ParamsAktivitas {
    /// Jumlah jam ke belakang yang ingin ditampilkan.
    #[serde(default = "jam_bawaan")]
    pub jam: u32,
}

fn jam_bawaan() -> u32 {
    24
}

/// Permintaan penambangan satu blok.
#[derive(Debug, Clone, Deserialize)]
pub struct PermintaanTambang {
    /// Alamat penerima hadiah. Bila kosong, dipakai alamat penambang node.
    #[serde(default)]
    pub alamat_penambang: Option<String>,
}

/// Permintaan klaim faucet.
#[derive(Debug, Clone, Deserialize)]
pub struct PermintaanFaucet {
    /// Alamat penerima koin uji coba.
    pub alamat: String,
}

/// Permintaan pengaturan penambangan otomatis.
#[derive(Debug, Clone, Deserialize)]
pub struct PermintaanPenambanganOtomatis {
    /// `true` untuk mengaktifkan.
    pub aktif: bool,
}

/// Parameter pencarian global.
#[derive(Debug, Clone, Deserialize)]
pub struct ParamsCari {
    /// Kueri pencarian.
    #[serde(default)]
    pub q: String,
}

/// Respons pemeriksaan kesehatan node.
#[derive(Debug, Clone, Serialize)]
pub struct ResponKesehatan {
    /// Status layanan.
    pub status: String,
    /// Versi node.
    pub versi: String,
    /// Nama jaringan.
    pub jaringan: String,
    /// Ketinggian rantai saat ini.
    pub tinggi: u64,
    /// Uptime dalam detik.
    pub uptime_detik: i64,
    /// Status penambangan.
    pub sedang_menambang: bool,
    /// Jumlah pelanggan WebSocket.
    pub pelanggan_realtime: usize,
}

/// Ringkasan satu blok untuk daftar (tanpa daftar transaksi penuh).
#[derive(Debug, Clone, Serialize)]
pub struct RingkasBlok {
    /// Ketinggian blok.
    pub indeks: u64,
    /// Hash header.
    pub hash: String,
    /// Hash blok sebelumnya.
    pub hash_sebelumnya: String,
    /// Stempel waktu.
    pub waktu_dibuat: i64,
    /// Tingkat kesulitan.
    pub tingkat_kesulitan: u32,
    /// Nonce.
    pub nonce: u64,
    /// Jumlah transaksi.
    pub jumlah_transaksi: usize,
    /// Jumlah transaksi transfer.
    pub jumlah_transfer: usize,
    /// Alamat penambang.
    pub penambang: Option<String>,
    /// Total nilai transfer.
    pub total_nilai: u64,
    /// Total biaya.
    pub total_biaya: u64,
    /// Ukuran blok dalam byte (encoding kanonikal).
    pub ukuran_byte: usize,
}

/// Hasil klaim faucet.
#[derive(Debug, Clone, Serialize)]
pub struct ResponFaucet {
    /// Transaksi penerbitan yang dibuat.
    pub transaksi: nusachain_core::transaksi::Transaksi,
    /// Jumlah koin yang diberikan.
    pub jumlah: u64,
    /// Jeda minimum antar klaim, dalam detik.
    pub jeda_detik: i64,
}
