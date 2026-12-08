//! Model data yang dipakai antarmuka.
//!
//! Struktur di sini adalah cermin dari DTO di `nusachain-api`. Hanya field yang
//! benar-benar ditampilkan yang dipetakan, sehingga payload dari API tidak
//! memaksa antarmuka menyimpan data yang tidak dipakai.

use serde::Deserialize;

/// Amplop respons standar dari API.
#[derive(Debug, Clone, Deserialize)]
pub struct Amplop<T> {
    /// Status keberhasilan.
    pub sukses: bool,
    /// Payload bila berhasil.
    pub data: Option<T>,
    /// Metadata paginasi bila ada.
    pub meta: Option<Meta>,
    /// Detail galat bila gagal.
    pub galat: Option<GalatApi>,
}

/// Detail galat dari API.
#[derive(Debug, Clone, Deserialize)]
pub struct GalatApi {
    /// Kode galat yang stabil.
    pub kode: String,
    /// Pesan berbahasa Indonesia.
    pub pesan: String,
}

/// Metadata paginasi.
#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    /// Halaman saat ini.
    pub halaman: usize,
    /// Jumlah item per halaman.
    pub per_halaman: usize,
    /// Total item.
    pub total: usize,
    /// Total halaman.
    pub total_halaman: usize,
}

/// Ringkasan kondisi rantai.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Ringkasan {
    /// Ketinggian rantai.
    pub tinggi: u64,
    /// Jumlah blok.
    pub jumlah_blok: usize,
    /// Jumlah transaksi terindeks.
    pub jumlah_transaksi: u64,
    /// Transaksi menunggu.
    pub transaksi_tertunda: usize,
    /// Total transaksi transfer.
    pub total_transfer: usize,
    /// Kesulitan saat ini.
    pub kesulitan: u32,
    /// Kesulitan berikutnya.
    pub kesulitan_berikutnya: u32,
    /// Rata-rata waktu blok.
    pub waktu_blok_rata_rata: Option<f64>,
    /// Total suplai.
    pub total_suplai: u64,
    /// Hadiah blok berikutnya.
    pub hadiah_blok: u64,
    /// Jumlah akun.
    pub jumlah_akun: usize,
    /// Hash pucuk.
    pub hash_pucuk: String,
    /// Waktu blok pucuk.
    pub waktu_blok_terakhir: i64,
    /// Kerja kumulatif.
    pub kerja_kumulatif: String,
    /// Status penambang otomatis.
    pub penambangan_otomatis: bool,
    /// Status proses tambang.
    pub sedang_menambang: bool,
    /// Nama jaringan.
    pub id_jaringan: String,
    /// Versi node.
    pub versi: String,
    /// Uptime node.
    pub uptime_detik: i64,
    /// Ukuran basis data.
    pub ukuran_penyimpanan: u64,
}

/// Satu transaksi.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Transaksi {
    /// Jenis transaksi (`transfer`, `hadiah_penambang`, `faucet`, `genesis`).
    pub jenis: String,
    /// Alamat pengirim (kosong untuk transaksi penerbitan).
    pub pengirim: String,
    /// Alamat penerima.
    pub penerima: String,
    /// Nilai dalam satuan terkecil.
    pub jumlah: u64,
    /// Biaya transaksi.
    pub biaya_transaksi: u64,
    /// Nonce pengirim.
    pub nonce: u64,
    /// Tanda tangan Ed25519.
    pub tanda_tangan: Option<String>,
    /// Hash transaksi.
    pub hash: String,
}

impl Transaksi {
    /// Label jenis transaksi untuk ditampilkan.
    pub fn label_jenis(&self) -> &str {
        match self.jenis.as_str() {
            "transfer" => "Transfer",
            "hadiah_penambang" => "Hadiah Penambang",
            "faucet" => "Faucet Testnet",
            "genesis" => "Alokasi Genesis",
            lain => lain,
        }
    }

    /// `true` bila transaksi ini menerbitkan koin baru.
    pub fn adalah_penerbitan(&self) -> bool {
        self.jenis != "transfer"
    }
}

/// Satu blok lengkap.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Blok {
    /// Ketinggian blok.
    pub indeks: u64,
    /// Stempel waktu.
    pub waktu_dibuat: i64,
    /// Hash blok sebelumnya.
    pub hash_sebelumnya: String,
    /// Akar Merkle transaksi.
    pub akar_transaksi: String,
    /// Tingkat kesulitan.
    pub tingkat_kesulitan: u32,
    /// Nonce.
    pub nonce: u64,
    /// Hash blok.
    pub hash: String,
    /// Daftar transaksi.
    pub daftar_transaksi: Vec<Transaksi>,
}

impl Blok {
    /// Alamat penambang penerima hadiah.
    pub fn penambang(&self) -> Option<&str> {
        self.daftar_transaksi
            .iter()
            .find(|tx| tx.jenis == "hadiah_penambang")
            .map(|tx| tx.penerima.as_str())
    }

    /// Total nilai transfer pada blok.
    pub fn total_nilai(&self) -> u64 {
        self.daftar_transaksi
            .iter()
            .filter(|tx| tx.jenis == "transfer")
            .fold(0u64, |akumulasi, tx| akumulasi.saturating_add(tx.jumlah))
    }

    /// Total biaya transaksi pada blok.
    pub fn total_biaya(&self) -> u64 {
        self.daftar_transaksi.iter().fold(0u64, |akumulasi, tx| {
            akumulasi.saturating_add(tx.biaya_transaksi)
        })
    }
}

/// Ringkasan blok untuk daftar.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RingkasBlok {
    /// Ketinggian.
    pub indeks: u64,
    /// Hash blok.
    pub hash: String,
    /// Hash sebelumnya.
    pub hash_sebelumnya: String,
    /// Stempel waktu.
    pub waktu_dibuat: i64,
    /// Tingkat kesulitan.
    pub tingkat_kesulitan: u32,
    /// Nonce.
    pub nonce: u64,
    /// Jumlah transaksi.
    pub jumlah_transaksi: usize,
    /// Jumlah transfer.
    pub jumlah_transfer: usize,
    /// Alamat penambang.
    pub penambang: Option<String>,
    /// Total nilai transfer.
    pub total_nilai: u64,
    /// Total biaya.
    pub total_biaya: u64,
    /// Ukuran blok.
    pub ukuran_byte: usize,
}

/// Catatan transaksi terkonfirmasi.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CatatanTransaksi {
    /// Transaksi.
    pub transaksi: Transaksi,
    /// Ketinggian blok.
    pub blok: u64,
    /// Posisi dalam blok.
    pub posisi: usize,
    /// Waktu blok.
    pub waktu: i64,
    /// Nomor urut global.
    pub urutan: u64,
}

/// Rujukan ringkas untuk riwayat akun.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RujukanTransaksi {
    /// Hash transaksi.
    pub hash: String,
    /// Ketinggian blok.
    pub blok: u64,
    /// Posisi dalam blok.
    pub posisi: usize,
    /// Waktu blok.
    pub waktu: i64,
    /// `true` bila alamat adalah pengirim.
    pub keluar: bool,
    /// Nilai yang dipindahkan.
    pub jumlah: u64,
    /// Alamat lawan.
    pub lawan: String,
}

/// Informasi akun.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct InfoAkun {
    /// Alamat.
    pub alamat: String,
    /// Saldo.
    pub saldo: u64,
    /// Nonce terakhir.
    pub nonce: u64,
    /// Jumlah transaksi keluar.
    pub jumlah_transaksi_keluar: u64,
    /// Jumlah transaksi masuk.
    pub jumlah_transaksi_masuk: u64,
    /// Total diterima.
    pub diterima: u64,
    /// Total dikirim.
    pub dikirim: u64,
    /// Total biaya dibayar.
    pub total_biaya: u64,
    /// Riwayat transaksi.
    pub riwayat: Vec<RujukanTransaksi>,
}

/// Statistik jaringan.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StatistikJaringan {
    /// Nama jaringan.
    pub id_jaringan: String,
    /// Versi node.
    pub versi: String,
    /// Mode jaringan.
    pub mode_jaringan: String,
    /// Jumlah peer.
    pub jumlah_peer: usize,
    /// Ketinggian.
    pub tinggi: u64,
    /// Jumlah blok.
    pub jumlah_blok: usize,
    /// Kesulitan.
    pub kesulitan: u32,
    /// Kesulitan berikutnya.
    pub kesulitan_berikutnya: u32,
    /// Perkiraan hash per blok.
    pub perkiraan_hash_per_blok: u64,
    /// Kerja kumulatif.
    pub kerja_kumulatif: String,
    /// Rata-rata waktu blok.
    pub waktu_blok_rata_rata: Option<f64>,
    /// Target waktu blok.
    pub waktu_blok_target: i64,
    /// Total suplai.
    pub total_suplai: u64,
    /// Hadiah blok berikutnya.
    pub hadiah_blok: u64,
    /// Jumlah akun.
    pub jumlah_akun: usize,
    /// Jumlah transaksi.
    pub jumlah_transaksi: u64,
    /// Transaksi menunggu.
    pub transaksi_tertunda: usize,
    /// Status penambang otomatis.
    pub penambangan_otomatis: bool,
    /// Status proses tambang.
    pub sedang_menambang: bool,
    /// Status faucet.
    pub faucet_aktif: bool,
    /// Uptime.
    pub uptime_detik: i64,
    /// Ukuran basis data.
    pub ukuran_penyimpanan: u64,
    /// Jalur data.
    pub jalur_data: String,
}

/// Satu titik data aktivitas per jam.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AktivitasJam {
    /// Label jam.
    pub label: String,
    /// Stempel waktu.
    pub waktu: i64,
    /// Jumlah transaksi.
    pub transaksi: u64,
    /// Jumlah blok.
    pub blok: u64,
}

/// Bukti inklusi Merkle.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BuktiMerkle {
    /// Hash transaksi.
    pub hash_transaksi: String,
    /// Posisi transaksi.
    pub indeks: usize,
    /// Jumlah daun.
    pub total_daun: usize,
    /// Jalur bukti.
    pub jalur: Vec<LangkahMerkle>,
}

/// Satu langkah pada jalur bukti Merkle.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LangkahMerkle {
    /// `true` bila simpul pendamping di sisi kiri.
    pub pendamping_kiri: bool,
    /// Hash simpul pendamping.
    pub hash_pendamping: String,
}

/// Hasil pencarian global.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "tipe", rename_all = "snake_case")]
pub enum HasilPencarian {
    /// Blok ditemukan.
    Blok {
        /// Blok yang cocok.
        blok: Blok,
    },
    /// Transaksi ditemukan.
    Transaksi {
        /// Catatan transaksi.
        transaksi: Box<CatatanTransaksi>,
    },
    /// Akun ditemukan.
    Akun {
        /// Alamat akun.
        alamat: String,
    },
    /// Tidak ada yang cocok.
    TidakDitemukan {
        /// Kueri asli.
        kueri: String,
    },
}

/// Entri mempool.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EntriMempool {
    /// Transaksi menunggu.
    pub transaksi: Transaksi,
    /// Waktu masuk.
    pub waktu_masuk: i64,
}

/// Isi antrean mempool.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IsiMempool {
    /// Jumlah transaksi.
    pub jumlah: usize,
    /// Kapasitas.
    pub kapasitas: usize,
    /// Biaya minimum.
    pub biaya_minimum: u64,
    /// Total biaya.
    pub total_biaya: u64,
    /// Daftar entri.
    pub entri: Vec<EntriMempool>,
}

/// Respons klaim faucet.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResponFaucet {
    /// Transaksi penerbitan.
    pub transaksi: Transaksi,
    /// Jumlah yang diberikan.
    pub jumlah: u64,
    /// Jeda antar klaim.
    pub jeda_detik: i64,
}

/// Metadata API yang dilaporkan node, termasuk batas laju yang berlaku.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct IndeksApi {
    /// Batas permintaan tulis per menit per alamat IP.
    pub batas_tulis_per_menit: u32,
}

/// Status kesehatan node.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Kesehatan {
    /// Status layanan.
    pub status: String,
    /// Versi.
    pub versi: String,
    /// Jaringan.
    pub jaringan: String,
    /// Ketinggian.
    pub tinggi: u64,
    /// Uptime.
    pub uptime_detik: i64,
    /// Status penambangan.
    pub sedang_menambang: bool,
    /// Pelanggan realtime.
    pub pelanggan_realtime: usize,
}
