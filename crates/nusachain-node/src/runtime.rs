//! Runtime node: satu kesatuan rantai, buku besar, mempool, dan penyimpanan.
//!
//! # Model konkurensi
//!
//! Node dibungkus [`tokio::sync::RwLock`]. Pembacaan (query explorer) memakai
//! kunci baca dan dapat berjalan paralel. Penulisan (tambah blok, tambah
//! transaksi) memakai kunci tulis.
//!
//! Penambangan **tidak** dilakukan sambil memegang kunci tulis, karena proses
//! itu memakan waktu lama dan akan memblokir seluruh pembacaan. Alurnya:
//!
//! 1. Ambil kunci baca, susun pekerjaan tambang (pucuk, kesulitan, transaksi).
//! 2. Lepas kunci, jalankan Proof-of-Work di thread terpisah (`spawn_blocking`).
//! 3. Ambil kunci tulis, validasi ulang blok hasil tambang, lalu komit.
//!
//! Langkah 3 memvalidasi ulang secara penuh. Bila ada blok lain yang lebih dulu
//! masuk, blok hasil tambang ditolak dengan galat konsensus — bukan diam-diam
//! menimpa state.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::Serialize;
use tokio::sync::{broadcast, RwLock};

use nusachain_core::blok::Blok;
use nusachain_core::konsensus::MesinKonsensus;
use nusachain_core::konstanta::{
    hadiah_pada_tinggi, BATAS_TRANSAKSI_PER_BLOK, WAKTU_BLOK_TARGET_DETIK,
};
use nusachain_core::mempool::Mempool;
use nusachain_core::rantai::RantaiBlok;
use nusachain_core::status::StatusBukuBesar;
use nusachain_core::transaksi::{apakah_alamat_valid, JenisTransaksi, Transaksi};
use nusachain_storage::{
    kumpulkan_akun_terdampak, CatatanTransaksi, Penyimpanan, RujukanTransaksi,
};

use crate::faucet::Faucet;
use crate::galat::GalatNode;
use crate::konfigurasi::KonfigurasiNode;
use crate::peristiwa::Peristiwa;
use crate::waktu_unix_sekarang;

/// Status node yang dibagikan ke seluruh handler API.
pub type StatusBersama = Arc<RwLock<RuntimeNode>>;

/// Versi crate node, diambil saat kompilasi.
pub const VERSI_NODE: &str = env!("CARGO_PKG_VERSION");

/// Ringkasan kondisi rantai untuk dasbor.
#[derive(Debug, Clone, Serialize)]
pub struct RingkasanNode {
    /// Ketinggian blok pucuk.
    pub tinggi: u64,
    /// Jumlah blok pada rantai.
    pub jumlah_blok: usize,
    /// Jumlah transaksi terindeks.
    pub jumlah_transaksi: u64,
    /// Jumlah transaksi menunggu di mempool.
    pub transaksi_tertunda: usize,
    /// Jumlah transaksi transfer pada seluruh rantai.
    pub total_transfer: usize,
    /// Tingkat kesulitan blok pucuk.
    pub kesulitan: u32,
    /// Tingkat kesulitan yang diwajibkan untuk blok berikutnya.
    pub kesulitan_berikutnya: u32,
    /// Rata-rata waktu antar blok, dalam detik.
    pub waktu_blok_rata_rata: Option<f64>,
    /// Total koin beredar, dalam satuan terkecil.
    pub total_suplai: u64,
    /// Hadiah blok berikutnya, dalam satuan terkecil.
    pub hadiah_blok: u64,
    /// Jumlah akun yang pernah terlibat transaksi.
    pub jumlah_akun: usize,
    /// Hash blok pucuk.
    pub hash_pucuk: String,
    /// Stempel waktu blok pucuk.
    pub waktu_blok_terakhir: i64,
    /// Kerja kumulatif rantai sebagai string (melebihi rentang `u64`).
    pub kerja_kumulatif: String,
    /// `true` bila penambang otomatis aktif.
    pub penambangan_otomatis: bool,
    /// `true` bila proses tambang sedang berjalan.
    pub sedang_menambang: bool,
    /// Nama jaringan.
    pub id_jaringan: String,
    /// Versi node.
    pub versi: String,
    /// Uptime node dalam detik.
    pub uptime_detik: i64,
    /// Ukuran berkas basis data dalam byte.
    pub ukuran_penyimpanan: u64,
}

/// Informasi lengkap satu akun.
#[derive(Debug, Clone, Serialize)]
pub struct InfoAkun {
    /// Alamat Ed25519.
    pub alamat: String,
    /// Saldo saat ini.
    pub saldo: u64,
    /// Nonce transaksi keluar terakhir.
    pub nonce: u64,
    /// Jumlah transaksi keluar.
    pub jumlah_transaksi_keluar: u64,
    /// Jumlah transaksi masuk.
    pub jumlah_transaksi_masuk: u64,
    /// Total nilai yang pernah diterima.
    pub diterima: u64,
    /// Total nilai yang pernah dikirim.
    pub dikirim: u64,
    /// Total biaya transaksi yang pernah dibayar.
    pub total_biaya: u64,
    /// Riwayat transaksi terbaru.
    pub riwayat: Vec<RujukanTransaksi>,
}

/// Satu titik data aktivitas per jam untuk grafik dasbor.
#[derive(Debug, Clone, Serialize)]
pub struct AktivitasJam {
    /// Label jam dalam format `HH:00`.
    pub label: String,
    /// Stempel waktu awal jam (detik Unix).
    pub waktu: i64,
    /// Jumlah transaksi pada jam tersebut.
    pub transaksi: u64,
    /// Jumlah blok pada jam tersebut.
    pub blok: u64,
}

/// Statistik jaringan untuk halaman analitik.
#[derive(Debug, Clone, Serialize)]
pub struct StatistikJaringan {
    /// Nama jaringan.
    pub id_jaringan: String,
    /// Versi node.
    pub versi: String,
    /// Mode jaringan yang sebenarnya berjalan.
    pub mode_jaringan: String,
    /// Jumlah peer terhubung selain node ini.
    pub jumlah_peer: usize,
    /// Ketinggian rantai.
    pub tinggi: u64,
    /// Jumlah blok.
    pub jumlah_blok: usize,
    /// Tingkat kesulitan saat ini.
    pub kesulitan: u32,
    /// Tingkat kesulitan berikutnya.
    pub kesulitan_berikutnya: u32,
    /// Perkiraan hash per blok pada kesulitan saat ini.
    pub perkiraan_hash_per_blok: u64,
    /// Kerja kumulatif rantai.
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
    /// Jumlah transaksi terindeks.
    pub jumlah_transaksi: u64,
    /// Jumlah transaksi menunggu.
    pub transaksi_tertunda: usize,
    /// Status penambang otomatis.
    pub penambangan_otomatis: bool,
    /// Status proses tambang.
    pub sedang_menambang: bool,
    /// Status faucet.
    pub faucet_aktif: bool,
    /// Uptime node.
    pub uptime_detik: i64,
    /// Ukuran basis data.
    pub ukuran_penyimpanan: u64,
    /// Jalur berkas basis data.
    pub jalur_data: String,
}

/// Hasil pencarian global.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "tipe", rename_all = "snake_case")]
pub enum HasilPencarian {
    /// Kueri cocok dengan sebuah blok.
    Blok {
        /// Blok yang ditemukan.
        blok: Blok,
    },
    /// Kueri cocok dengan sebuah transaksi.
    Transaksi {
        /// Catatan transaksi.
        transaksi: Box<CatatanTransaksi>,
    },
    /// Kueri cocok dengan sebuah akun.
    Akun {
        /// Alamat yang ditemukan.
        alamat: String,
    },
    /// Tidak ada yang cocok.
    TidakDitemukan {
        /// Kueri asli yang dikirim pengguna.
        kueri: String,
    },
}

/// Rencana kerja satu proses penambangan.
#[derive(Debug, Clone)]
pub struct PekerjaanTambang {
    /// Ketinggian blok yang akan ditambang.
    pub indeks: u64,
    /// Hash pucuk rantai.
    pub hash_sebelumnya: String,
    /// Tingkat kesulitan yang diwajibkan.
    pub tingkat_kesulitan: u32,
    /// Stempel waktu blok.
    pub waktu_dibuat: i64,
    /// Transaksi yang akan dimasukkan, sudah termasuk hadiah penambang.
    pub daftar_transaksi: Vec<Transaksi>,
    /// Alamat penerima hadiah.
    pub alamat_penambang: String,
}

/// Node NusaChain yang sedang berjalan.
pub struct RuntimeNode {
    rantai: RantaiBlok,
    buku_besar: StatusBukuBesar,
    mempool: Mempool,
    penyimpanan: Arc<Penyimpanan>,
    kanal: broadcast::Sender<Peristiwa>,
    konfigurasi: KonfigurasiNode,
    faucet: Faucet,
    mulai_pada: i64,
    sedang_menambang: Arc<AtomicBool>,
    pembatal_tambang: Arc<AtomicBool>,
    penambangan_otomatis: Arc<AtomicBool>,
}

impl RuntimeNode {
    /// Membuka node dari penyimpanan, atau menginisialisasi rantai baru bila
    /// basis data masih kosong.
    pub fn baru(konfigurasi: KonfigurasiNode) -> Result<Self, GalatNode> {
        let penyimpanan = Arc::new(Penyimpanan::buka(&konfigurasi.jalur_data)?);
        let blok_tersimpan = penyimpanan.muat_semua_blok()?;
        let sekarang = waktu_unix_sekarang();

        let (rantai, buku_besar) = if blok_tersimpan.is_empty() {
            let rantai = RantaiBlok::baru();
            let mut buku_besar = StatusBukuBesar::baru();
            buku_besar.terapkan_blok(rantai.blok_terakhir()?)?;
            penyimpanan.simpan_blok(rantai.blok_terakhir()?, &HashMap::new())?;
            (rantai, buku_besar)
        } else {
            // Rantai divalidasi penuh sebelum dipakai, sehingga data yang rusak
            // atau dimanipulasi tidak pernah masuk ke state node.
            let rantai = RantaiBlok::dari_daftar_blok(blok_tersimpan)?;
            let mut buku_besar = StatusBukuBesar::baru();
            for blok in &rantai.daftar_blok {
                buku_besar.terapkan_blok(blok)?;
            }
            (rantai, buku_besar)
        };

        let mut mempool = Mempool::baru();
        mempool.entri = penyimpanan.muat_mempool()?;
        mempool.bersihkan_kedaluwarsa(sekarang);

        let (kanal, _) = broadcast::channel(512);

        Ok(Self {
            rantai,
            buku_besar,
            mempool,
            penyimpanan,
            kanal,
            faucet: Faucet::baru(konfigurasi.faucet_aktif),
            penambangan_otomatis: Arc::new(AtomicBool::new(konfigurasi.penambangan_otomatis)),
            konfigurasi,
            mulai_pada: sekarang,
            sedang_menambang: Arc::new(AtomicBool::new(false)),
            pembatal_tambang: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Membuat node dengan penyimpanan sementara (untuk pengujian).
    pub fn untuk_uji(konfigurasi: KonfigurasiNode) -> Result<Self, GalatNode> {
        Self::baru(konfigurasi)
    }

    // ---------------------------------------------------------------- aksesori

    /// Rantai blok saat ini.
    pub fn rantai(&self) -> &RantaiBlok {
        &self.rantai
    }

    /// Buku besar saat ini.
    pub fn buku_besar(&self) -> &StatusBukuBesar {
        &self.buku_besar
    }

    /// Antrean mempool saat ini.
    pub fn mempool(&self) -> &Mempool {
        &self.mempool
    }

    /// Penyimpanan persisten.
    pub fn penyimpanan(&self) -> &Arc<Penyimpanan> {
        &self.penyimpanan
    }

    /// Konfigurasi node.
    pub fn konfigurasi(&self) -> &KonfigurasiNode {
        &self.konfigurasi
    }

    /// Layanan faucet.
    pub fn faucet(&self) -> &Faucet {
        &self.faucet
    }

    /// Penanda proses penambangan (untuk dijaga lintas task).
    pub fn penanda_menambang(&self) -> Arc<AtomicBool> {
        self.sedang_menambang.clone()
    }

    /// Sinyal pembatalan penambangan.
    pub fn pembatal_tambang(&self) -> Arc<AtomicBool> {
        self.pembatal_tambang.clone()
    }

    /// Penanda penambangan otomatis.
    pub fn penanda_otomatis(&self) -> Arc<AtomicBool> {
        self.penambangan_otomatis.clone()
    }

    /// `true` bila penambangan otomatis aktif.
    pub fn penambangan_otomatis(&self) -> bool {
        self.penambangan_otomatis.load(Ordering::Relaxed)
    }

    /// `true` bila proses tambang sedang berjalan.
    pub fn sedang_menambang(&self) -> bool {
        self.sedang_menambang.load(Ordering::Relaxed)
    }

    /// Mengaktifkan atau menonaktifkan penambangan otomatis.
    pub fn atur_penambangan_otomatis(&mut self, aktif: bool) {
        self.penambangan_otomatis.store(aktif, Ordering::Relaxed);
        self.terbitkan(Peristiwa::StatusPenambangan {
            sedang_menambang: self.sedang_menambang(),
            otomatis: aktif,
        });
    }

    /// Meminta penambangan yang sedang berjalan untuk berhenti.
    pub fn batalkan_penambangan(&self) {
        self.pembatal_tambang.store(true, Ordering::Relaxed);
    }

    /// Berlangganan bus peristiwa.
    pub fn berlangganan(&self) -> broadcast::Receiver<Peristiwa> {
        self.kanal.subscribe()
    }

    /// Jumlah pelanggan peristiwa aktif.
    pub fn jumlah_pelanggan(&self) -> usize {
        self.kanal.receiver_count()
    }

    // ------------------------------------------------------------------ ringkasan

    /// Ringkasan kondisi rantai untuk dasbor.
    pub fn ringkasan(&self) -> RingkasanNode {
        let tinggi = self.rantai.tinggi();
        let (hash_pucuk, waktu_blok_terakhir) = match self.rantai.blok_terakhir() {
            Ok(blok) => (blok.hash.clone(), blok.waktu_dibuat),
            Err(_) => (String::new(), 0),
        };

        RingkasanNode {
            tinggi,
            jumlah_blok: self.rantai.jumlah_blok(),
            jumlah_transaksi: self.penyimpanan.jumlah_transaksi().unwrap_or(0),
            transaksi_tertunda: self.mempool.jumlah(),
            total_transfer: self.rantai.total_transfer(),
            kesulitan: self
                .rantai
                .blok_terakhir()
                .map(|b| b.tingkat_kesulitan)
                .unwrap_or(0),
            kesulitan_berikutnya: self.rantai.hitung_kesulitan_berikutnya(),
            waktu_blok_rata_rata: self.rantai.rata_rata_waktu_blok(10),
            total_suplai: self.buku_besar.total_suplai(),
            hadiah_blok: hadiah_pada_tinggi(tinggi + 1),
            jumlah_akun: self.buku_besar.jumlah_akun(),
            hash_pucuk,
            waktu_blok_terakhir,
            kerja_kumulatif: self.rantai.kerja_kumulatif().to_string(),
            penambangan_otomatis: self.penambangan_otomatis(),
            sedang_menambang: self.sedang_menambang(),
            id_jaringan: self.konfigurasi.id_jaringan.clone(),
            versi: VERSI_NODE.to_string(),
            uptime_detik: waktu_unix_sekarang() - self.mulai_pada,
            ukuran_penyimpanan: self
                .penyimpanan
                .statistik()
                .map(|s| s.ukuran_berkas)
                .unwrap_or(0),
        }
    }

    /// Statistik jaringan lengkap.
    pub fn statistik_jaringan(&self) -> StatistikJaringan {
        let ringkasan = self.ringkasan();
        let statistik_penyimpanan = self.penyimpanan.statistik().ok();

        StatistikJaringan {
            id_jaringan: ringkasan.id_jaringan,
            versi: ringkasan.versi,
            mode_jaringan: "single-node (localnet)".to_string(),
            jumlah_peer: 0,
            tinggi: ringkasan.tinggi,
            jumlah_blok: ringkasan.jumlah_blok,
            kesulitan: ringkasan.kesulitan,
            kesulitan_berikutnya: ringkasan.kesulitan_berikutnya,
            perkiraan_hash_per_blok: MesinKonsensus::perkiraan_hash_per_blok(ringkasan.kesulitan),
            kerja_kumulatif: ringkasan.kerja_kumulatif,
            waktu_blok_rata_rata: ringkasan.waktu_blok_rata_rata,
            waktu_blok_target: WAKTU_BLOK_TARGET_DETIK,
            total_suplai: ringkasan.total_suplai,
            hadiah_blok: ringkasan.hadiah_blok,
            jumlah_akun: ringkasan.jumlah_akun,
            jumlah_transaksi: ringkasan.jumlah_transaksi,
            transaksi_tertunda: ringkasan.transaksi_tertunda,
            penambangan_otomatis: ringkasan.penambangan_otomatis,
            sedang_menambang: ringkasan.sedang_menambang,
            faucet_aktif: self.faucet.aktif(),
            uptime_detik: ringkasan.uptime_detik,
            ukuran_penyimpanan: statistik_penyimpanan.map(|s| s.ukuran_berkas).unwrap_or(0),
            jalur_data: self.penyimpanan.jalur().display().to_string(),
        }
    }

    /// Aktivitas transaksi dan blok per jam untuk `jumlah_jam` jam terakhir.
    pub fn aktivitas_per_jam(&self, jumlah_jam: u32) -> Vec<AktivitasJam> {
        let jumlah_jam = jumlah_jam.clamp(1, 168) as usize;
        let sekarang = waktu_unix_sekarang();
        let jam_sekarang = sekarang - (sekarang % 3_600);
        let jam_awal = jam_sekarang - ((jumlah_jam as i64 - 1) * 3_600);

        let mut transaksi = vec![0u64; jumlah_jam];
        let mut blok = vec![0u64; jumlah_jam];

        for satu_blok in &self.rantai.daftar_blok {
            if satu_blok.waktu_dibuat < jam_awal {
                continue;
            }
            let selisih = satu_blok.waktu_dibuat - jam_awal;
            let indeks = (selisih / 3_600) as usize;
            if indeks < jumlah_jam {
                blok[indeks] += 1;
                transaksi[indeks] += satu_blok.daftar_transaksi.len() as u64;
            }
        }

        (0..jumlah_jam)
            .map(|i| {
                let waktu = jam_awal + (i as i64 * 3_600);
                let jam = ((waktu % 86_400) / 3_600) as u32;
                AktivitasJam {
                    label: format!("{jam:02}:00"),
                    waktu,
                    transaksi: transaksi[i],
                    blok: blok[i],
                }
            })
            .collect()
    }

    // ------------------------------------------------------------------- kueri

    /// Blok terbaru, terurut dari pucuk ke belakang.
    pub fn blok_terbaru(&self, batas: usize) -> Vec<Blok> {
        let batas = batas.min(self.rantai.daftar_blok.len());
        self.rantai
            .daftar_blok
            .iter()
            .rev()
            .take(batas)
            .cloned()
            .collect()
    }

    /// Mengambil satu blok berdasarkan ketinggian.
    pub fn blok(&self, tinggi: u64) -> Result<Blok, GalatNode> {
        if let Some(blok) = self.rantai.ambil_blok(tinggi) {
            return Ok(blok.clone());
        }

        self.penyimpanan
            .muat_blok(tinggi)
            .map_err(|_| GalatNode::TidakDitemukan(format!("blok #{tinggi} tidak ditemukan")))
    }

    /// Transaksi terbaru dari indeks.
    pub fn transaksi_terbaru(&self, batas: usize) -> Vec<CatatanTransaksi> {
        self.penyimpanan
            .muat_transaksi_terbaru(batas)
            .unwrap_or_default()
    }

    /// Mencari satu transaksi berdasarkan hash.
    pub fn transaksi(&self, hash: &str) -> Result<CatatanTransaksi, GalatNode> {
        self.penyimpanan
            .muat_transaksi(hash)?
            .ok_or_else(|| GalatNode::TidakDitemukan(format!("transaksi {hash} tidak ditemukan")))
    }

    /// Informasi lengkap sebuah akun.
    pub fn info_akun(&self, alamat: &str) -> Result<InfoAkun, GalatNode> {
        if !apakah_alamat_valid(alamat) {
            return Err(GalatNode::PermintaanTidakValid(format!(
                "alamat tidak valid: {alamat}"
            )));
        }

        let riwayat = self.penyimpanan.muat_riwayat_alamat(alamat)?;
        let akun = self.buku_besar.ambil_akun(alamat);

        let diterima = riwayat
            .iter()
            .filter(|r| !r.keluar)
            .fold(0u64, |akumulasi, r| akumulasi.saturating_add(r.jumlah));
        let dikirim = riwayat
            .iter()
            .filter(|r| r.keluar)
            .fold(0u64, |akumulasi, r| akumulasi.saturating_add(r.jumlah));

        let total_biaya = riwayat
            .iter()
            .filter(|r| r.keluar)
            .filter_map(|r| self.penyimpanan.muat_transaksi(&r.hash).ok().flatten())
            .fold(0u64, |akumulasi, catatan| {
                akumulasi.saturating_add(catatan.transaksi.biaya_transaksi)
            });

        Ok(InfoAkun {
            alamat: alamat.to_string(),
            saldo: self.buku_besar.ambil_saldo(alamat),
            nonce: self.buku_besar.ambil_nonce(alamat),
            jumlah_transaksi_keluar: akun.map(|a| a.jumlah_transaksi_keluar).unwrap_or(0),
            jumlah_transaksi_masuk: akun.map(|a| a.jumlah_transaksi_masuk).unwrap_or(0),
            diterima,
            dikirim,
            total_biaya,
            riwayat,
        })
    }

    /// Pencarian global: ketinggian blok, hash blok, hash transaksi, atau alamat.
    pub fn cari(&self, kueri: &str) -> HasilPencarian {
        let kueri = kueri.trim();

        if kueri.is_empty() {
            return HasilPencarian::TidakDitemukan {
                kueri: kueri.to_string(),
            };
        }

        // 1. Ketinggian blok (hanya angka, tanpa awalan nol ganda).
        if kueri.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(tinggi) = kueri.parse::<u64>() {
                if let Ok(blok) = self.blok(tinggi) {
                    return HasilPencarian::Blok { blok };
                }
            }
        }

        // 2. Hash 64 karakter heksadesimal: bisa transaksi, blok, atau alamat.
        if kueri.len() == 64 && kueri.bytes().all(|b| b.is_ascii_hexdigit()) {
            let kueri_kecil = kueri.to_ascii_lowercase();

            if let Ok(Some(catatan)) = self.penyimpanan.muat_transaksi(&kueri_kecil) {
                return HasilPencarian::Transaksi {
                    transaksi: Box::new(catatan),
                };
            }

            if let Some(blok) = self
                .rantai
                .daftar_blok
                .iter()
                .find(|b| b.hash == kueri_kecil)
            {
                return HasilPencarian::Blok { blok: blok.clone() };
            }

            if self.buku_besar.ambil_akun(&kueri_kecil).is_some() {
                return HasilPencarian::Akun {
                    alamat: kueri_kecil,
                };
            }

            // Alamat yang valid tetapi belum pernah bertransaksi tetap dianggap
            // ditemukan agar pengguna bisa melihat saldo nol.
            if apakah_alamat_valid(&kueri_kecil) {
                return HasilPencarian::Akun {
                    alamat: kueri_kecil,
                };
            }
        }

        HasilPencarian::TidakDitemukan {
            kueri: kueri.to_string(),
        }
    }

    // ------------------------------------------------------------------ mutasi

    /// Menerima transaksi transfer ke dalam mempool.
    ///
    /// Hanya transaksi bertanda tangan yang diterima dari luar. Transaksi
    /// penerbitan (hadiah, faucet, genesis) ditolak agar klien tidak dapat
    /// mencetak koin sendiri.
    pub fn kirim_transaksi(&mut self, transaksi: Transaksi) -> Result<Transaksi, GalatNode> {
        if transaksi.jenis != JenisTransaksi::Transfer {
            return Err(GalatNode::PermintaanTidakValid(
                "hanya transaksi transfer yang dapat dikirim melalui API".to_string(),
            ));
        }

        let sekarang = waktu_unix_sekarang();
        let nonce_diharapkan = self.mempool.nonce_berikut(
            &transaksi.pengirim,
            self.buku_besar.ambil_nonce(&transaksi.pengirim),
        );

        self.buku_besar
            .validasi_transfer(&transaksi, nonce_diharapkan)?;
        self.mempool.tambah(transaksi.clone(), sekarang)?;

        let _ = self.penyimpanan.simpan_mempool(&self.mempool.entri);

        self.terbitkan(Peristiwa::TransaksiBaru {
            transaksi: transaksi.clone(),
        });
        self.terbitkan_statistik();

        Ok(transaksi)
    }

    /// Membuat transaksi faucet untuk sebuah alamat.
    pub fn klaim_faucet(&mut self, alamat: &str) -> Result<Transaksi, GalatNode> {
        if !apakah_alamat_valid(alamat) {
            return Err(GalatNode::AlamatTidakValid(alamat.to_string()));
        }

        let sekarang = waktu_unix_sekarang();
        self.faucet.periksa(alamat, sekarang)?;

        let transaksi = Transaksi::buat_faucet(alamat, self.faucet.jumlah(), sekarang);
        self.mempool.tambah(transaksi.clone(), sekarang)?;
        self.faucet.catat_klaim(alamat, sekarang);

        let _ = self.penyimpanan.simpan_mempool(&self.mempool.entri);

        self.terbitkan(Peristiwa::TransaksiBaru {
            transaksi: transaksi.clone(),
        });

        Ok(transaksi)
    }

    /// Menyusun pekerjaan penambangan berikutnya.
    pub fn siapkan_pekerjaan_tambang(
        &self,
        alamat_penambang: Option<&str>,
    ) -> Result<PekerjaanTambang, GalatNode> {
        let alamat = alamat_penambang
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .or_else(|| self.konfigurasi.alamat_penambang_otomatis.clone())
            .ok_or_else(|| {
                GalatNode::AlamatTidakValid(
                    "alamat penambang wajib diisi untuk menerima hadiah blok".to_string(),
                )
            })?;

        if !apakah_alamat_valid(&alamat) {
            return Err(GalatNode::AlamatTidakValid(alamat));
        }

        let pucuk = self.rantai.blok_terakhir()?;
        let indeks = pucuk.indeks + 1;
        let sekarang = waktu_unix_sekarang();

        // Stempel waktu wajib lebih baru dari pucuk, bahkan bila jam sistem mundur.
        let waktu_dibuat = sekarang.max(pucuk.waktu_dibuat + 1);

        // Nonce awal untuk setiap pengirim diambil dari buku besar agar transaksi
        // yang nonce-nya belum berurutan tidak ikut terpilih.
        let mut nonce_awal: HashMap<String, u64> = HashMap::new();
        for entri in &self.mempool.entri {
            let pengirim = &entri.transaksi.pengirim;
            if !pengirim.is_empty() {
                nonce_awal
                    .entry(pengirim.clone())
                    .or_insert_with(|| self.buku_besar.ambil_nonce(pengirim));
            }
        }

        let terpilih = self
            .mempool
            .pilih_untuk_blok(BATAS_TRANSAKSI_PER_BLOK - 1, &nonce_awal);

        let total_biaya = terpilih.iter().fold(0u64, |akumulasi, tx| {
            akumulasi.saturating_add(tx.biaya_transaksi)
        });

        let hadiah = hadiah_pada_tinggi(indeks).saturating_add(total_biaya);

        let mut daftar_transaksi = Vec::with_capacity(terpilih.len() + 1);
        daftar_transaksi.push(Transaksi::buat_hadiah(indeks, &alamat, hadiah));
        daftar_transaksi.extend(terpilih);

        Ok(PekerjaanTambang {
            indeks,
            hash_sebelumnya: pucuk.hash.clone(),
            tingkat_kesulitan: self.rantai.hitung_kesulitan_berikutnya(),
            waktu_dibuat,
            daftar_transaksi,
            alamat_penambang: alamat,
        })
    }

    /// Mengkomit blok hasil penambangan.
    ///
    /// Urutan operasi dipilih agar disk menjadi titik commit: state di memori
    /// hanya berubah setelah blok berhasil ditulis dan diverifikasi.
    pub fn komit_blok(&mut self, blok: Blok) -> Result<Blok, GalatNode> {
        let sekarang = waktu_unix_sekarang();
        self.rantai.validasi_struktur_blok(&blok, sekarang)?;

        // Terapkan ke salinan agar kegagalan tidak merusak buku besar.
        let mut buku_besar_baru = self.buku_besar.clone();
        buku_besar_baru.terapkan_blok(&blok)?;

        let akun_terdampak = kumpulkan_akun_terdampak(&buku_besar_baru, &blok);
        self.penyimpanan.simpan_blok(&blok, &akun_terdampak)?;

        self.buku_besar = buku_besar_baru;
        self.rantai.daftar_blok.push(blok.clone());

        let hash_terkonfirmasi: Vec<String> = blok
            .daftar_transaksi
            .iter()
            .map(|tx| tx.hash.clone())
            .collect();
        self.mempool.hapus(&hash_terkonfirmasi);
        let _ = self.penyimpanan.simpan_mempool(&self.mempool.entri);

        self.terbitkan(Peristiwa::BlokBaru { blok: blok.clone() });
        for hash in &hash_terkonfirmasi {
            self.terbitkan(Peristiwa::TransaksiTerkonfirmasi {
                hash: hash.clone(),
                blok: blok.indeks,
            });
        }
        self.terbitkan_statistik();

        Ok(blok)
    }

    /// Menandai bahwa proses penambangan dimulai.
    ///
    /// Mengembalikan `false` bila sudah ada penambangan lain yang berjalan,
    /// sehingga pemanggil dapat menolak permintaan secara rapi.
    pub fn mulai_menambang(&self) -> bool {
        self.pembatal_tambang.store(false, Ordering::Relaxed);
        self.sedang_menambang
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// Menandai bahwa proses penambangan selesai.
    pub fn selesai_menambang(&self) {
        self.sedang_menambang.store(false, Ordering::Relaxed);
        self.terbitkan(Peristiwa::StatusPenambangan {
            sedang_menambang: false,
            otomatis: self.penambangan_otomatis(),
        });
    }

    // ------------------------------------------------------------------ internal

    fn terbitkan(&self, peristiwa: Peristiwa) {
        // Tidak ada pelanggan berarti peristiwa dibuang; ini bukan kondisi galat.
        let _ = self.kanal.send(peristiwa);
    }

    fn terbitkan_statistik(&self) {
        self.terbitkan(Peristiwa::StatistikJaringan {
            tinggi: self.rantai.tinggi(),
            transaksi_tertunda: self.mempool.jumlah(),
            kesulitan: self
                .rantai
                .blok_terakhir()
                .map(|b| b.tingkat_kesulitan)
                .unwrap_or(0),
        });
    }
}
