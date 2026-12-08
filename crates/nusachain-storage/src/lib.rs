//! Lapisan penyimpanan persisten NusaChain.
//!
//! # Keputusan arsitektur
//!
//! NusaChain memakai **redb**, basis data *key-value* tertanam yang ACID dan
//! ditulis sepenuhnya dalam Rust, sebagai penyimpanan otoritatif rantai.
//!
//! Alasan memilih penyimpanan tertanam alih-alih PostgreSQL:
//!
//! 1. **Rantai blok adalah sumber kebenaran konsensus.** Menempatkannya di
//!    belakang server basis data jaringan menambah titik kegagalan dan latensi
//!    yang tidak dibutuhkan oleh node tunggal.
//! 2. **Repositori harus dapat dijalankan tanpa prasyarat.** `cargo run` cukup;
//!    pengguna tidak perlu memasang PostgreSQL lebih dulu.
//! 3. **Indexer tetap terpisah.** Tabel `transaksi`, `akun`, dan `alamat` di sini
//!    bersifat **turunan** dan dapat dibangun ulang kapan pun dari tabel `blok`
//!    melalui [`Penyimpanan::bangun_ulang_indeks`]. Rancangan ini persis yang
//!    dibutuhkan bila nanti indexer PostgreSQL ditambahkan: indexer membaca
//!    rantai, bukan menjadi rantai.
//!
//! # Tabel
//!
//! | Tabel | Kunci | Nilai | Sifat |
//! | --- | --- | --- | --- |
//! | `blok` | ketinggian `u64` | encoding biner kanonikal | **otoritatif** |
//! | `transaksi` | hash | JSON `CatatanTransaksi` | turunan |
//! | `transaksi_urut` | nomor urut `u64` | hash | turunan |
//! | `akun` | alamat | JSON `Akun` | turunan |
//! | `alamat` | alamat | JSON daftar `RujukanTransaksi` | turunan |
//! | `meta` | nama kunci | JSON nilai | metadata |
//! | `mempool` | hash | JSON `EntriMempool` | sementara |

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

use redb::{Database, ReadableTable, ReadableTableMetadata, TableDefinition};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use nusachain_core::blok::Blok;
use nusachain_core::encoding::{decode_blok, encode_blok};
use nusachain_core::galat::GalatBlockchain;
use nusachain_core::mempool::EntriMempool;
use nusachain_core::status::{Akun, StatusBukuBesar};
use nusachain_core::transaksi::Transaksi;

/// Tabel blok otoritatif: ketinggian → encoding biner blok.
const TABEL_BLOK: TableDefinition<u64, &[u8]> = TableDefinition::new("blok");
/// Tabel transaksi: hash → JSON catatan transaksi.
const TABEL_TRANSAKSI: TableDefinition<&str, &str> = TableDefinition::new("transaksi");
/// Tabel urutan transaksi: nomor urut global → hash.
const TABEL_TRANSAKSI_URUT: TableDefinition<u64, &str> = TableDefinition::new("transaksi_urut");
/// Tabel akun: alamat → JSON akun.
const TABEL_AKUN: TableDefinition<&str, &str> = TableDefinition::new("akun");
/// Tabel riwayat alamat: alamat → JSON daftar rujukan transaksi.
const TABEL_ALAMAT: TableDefinition<&str, &str> = TableDefinition::new("alamat");
/// Tabel metadata rantai.
const TABEL_META: TableDefinition<&str, &str> = TableDefinition::new("meta");
/// Tabel mempool yang dipersistenkan agar tidak hilang saat restart.
const TABEL_MEMPOOL: TableDefinition<&str, &str> = TableDefinition::new("mempool");

/// Kunci pada tabel `meta`.
const META_TINGGI: &str = "tinggi";
const META_HASH_PUCUK: &str = "hash_pucuk";
const META_URUTAN_TRANSAKSI: &str = "urutan_transaksi";
const META_VERSI_SKEMA: &str = "versi_skema";

/// Versi skema penyimpanan. Dinaikkan bila tata letak tabel berubah.
pub const VERSI_SKEMA: u32 = 1;

/// Galat pada lapisan penyimpanan.
#[derive(Debug, Error)]
pub enum GalatPenyimpanan {
    /// Kegagalan dari mesin basis data.
    #[error("galat basis data: {0}")]
    BasisData(String),

    /// Kegagalan serialisasi/deserialisasi.
    #[error("galat serialisasi data: {0}")]
    Serialisasi(String),

    /// Kegagalan validasi domain.
    #[error(transparent)]
    Domain(#[from] GalatBlockchain),

    /// Blok yang diminta tidak ditemukan.
    #[error("blok pada ketinggian {0} tidak ditemukan")]
    BlokTidakDitemukan(u64),

    /// Skema basis data tidak cocok dengan versi aplikasi.
    #[error("versi skema penyimpanan {ditemukan} tidak didukung (diharapkan {diharapkan})")]
    SkemaTidakCocok { ditemukan: u32, diharapkan: u32 },
}

/// Mengubah galat pustaka menjadi galat penyimpanan.
fn db<T, E: std::fmt::Display>(hasil: Result<T, E>) -> Result<T, GalatPenyimpanan> {
    hasil.map_err(|e| GalatPenyimpanan::BasisData(e.to_string()))
}

/// Catatan transaksi yang sudah masuk blok.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatatanTransaksi {
    /// Transaksi lengkap.
    pub transaksi: Transaksi,
    /// Ketinggian blok yang memuat transaksi ini.
    pub blok: u64,
    /// Posisi transaksi di dalam blok.
    pub posisi: usize,
    /// Stempel waktu blok.
    pub waktu: i64,
    /// Nomor urut global, dipakai untuk pengurutan dan paginasi.
    pub urutan: u64,
}

/// Rujukan ringkas untuk riwayat transaksi sebuah alamat.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RujukanTransaksi {
    /// Hash transaksi.
    pub hash: String,
    /// Ketinggian blok.
    pub blok: u64,
    /// Posisi di dalam blok.
    pub posisi: usize,
    /// Stempel waktu blok.
    pub waktu: i64,
    /// `true` bila alamat adalah pengirim.
    pub keluar: bool,
    /// Nilai yang dipindahkan.
    pub jumlah: u64,
    /// Alamat lawan transaksi.
    pub lawan: String,
}

/// Statistik ringkas isi basis data.
#[derive(Debug, Clone, Serialize)]
pub struct StatistikPenyimpanan {
    /// Jumlah blok tersimpan.
    pub jumlah_blok: u64,
    /// Jumlah transaksi terindeks.
    pub jumlah_transaksi: u64,
    /// Jumlah akun terindeks.
    pub jumlah_akun: u64,
    /// Ukuran berkas basis data dalam byte (bila tersedia).
    pub ukuran_berkas: u64,
}

/// Penyimpanan persisten rantai NusaChain.
pub struct Penyimpanan {
    db: Database,
    jalur: PathBuf,
}

impl Penyimpanan {
    /// Membuka atau membuat basis data pada jalur tertentu.
    ///
    /// Bila direktori induk belum ada, direktori dibuat terlebih dahulu.
    pub fn buka(jalur: impl AsRef<Path>) -> Result<Self, GalatPenyimpanan> {
        let jalur = jalur.as_ref().to_path_buf();

        if let Some(induk) = jalur.parent() {
            std::fs::create_dir_all(induk).map_err(|e| {
                GalatPenyimpanan::BasisData(format!(
                    "gagal membuat direktori {}: {e}",
                    induk.display()
                ))
            })?;
        }

        let db = db(Database::create(&jalur))?;
        let penyimpanan = Self { db, jalur };
        penyimpanan.pastikan_skema()?;
        Ok(penyimpanan)
    }

    /// Membuka basis data sementara di memori sistem berkas (untuk pengujian).
    pub fn sementara() -> Result<Self, GalatPenyimpanan> {
        let jalur = std::env::temp_dir().join(format!(
            "nusachain-uji-{}-{}.redb",
            std::process::id(),
            waktu_mikro()
        ));
        Self::buka(jalur)
    }

    /// Jalur berkas basis data.
    pub fn jalur(&self) -> &Path {
        &self.jalur
    }

    /// Memastikan seluruh tabel ada dan versi skema sesuai.
    fn pastikan_skema(&self) -> Result<(), GalatPenyimpanan> {
        let tulis = db(self.db.begin_write())?;
        {
            db(tulis.open_table(TABEL_BLOK))?;
            db(tulis.open_table(TABEL_TRANSAKSI))?;
            db(tulis.open_table(TABEL_TRANSAKSI_URUT))?;
            db(tulis.open_table(TABEL_AKUN))?;
            db(tulis.open_table(TABEL_ALAMAT))?;
            db(tulis.open_table(TABEL_MEMPOOL))?;
            let mut meta = db(tulis.open_table(TABEL_META))?;

            let versi_mentah =
                db(meta.get(META_VERSI_SKEMA))?.map(|nilai| nilai.value().to_string());
            let versi_tersimpan = match versi_mentah {
                Some(teks) => teks.parse::<u32>().unwrap_or(0),
                None => {
                    let versi = VERSI_SKEMA.to_string();
                    db(meta.insert(META_VERSI_SKEMA, versi.as_str()))?;
                    VERSI_SKEMA
                }
            };

            if versi_tersimpan != VERSI_SKEMA {
                return Err(GalatPenyimpanan::SkemaTidakCocok {
                    ditemukan: versi_tersimpan,
                    diharapkan: VERSI_SKEMA,
                });
            }
        }
        db(tulis.commit())?;
        Ok(())
    }

    /// Menyimpan satu blok beserta seluruh indeks turunannya secara atomik.
    ///
    /// Parameter `akun_terdampak` hanya berisi akun yang berubah karena blok ini,
    /// sehingga penulisan tetap ringkas meski jumlah akun bertambah.
    pub fn simpan_blok(
        &self,
        blok: &Blok,
        akun_terdampak: &HashMap<String, Akun>,
    ) -> Result<(), GalatPenyimpanan> {
        let tulis = db(self.db.begin_write())?;

        {
            let mut tabel_blok = db(tulis.open_table(TABEL_BLOK))?;
            db(tabel_blok.insert(blok.indeks, encode_blok(blok).as_slice()))?;

            let mut meta = db(tulis.open_table(TABEL_META))?;
            db(meta.insert(META_TINGGI, blok.indeks.to_string().as_str()))?;
            db(meta.insert(META_HASH_PUCUK, blok.hash.as_str()))?;

            // Nomor urut global transaksi dilanjutkan dari nilai tersimpan.
            let mut urutan: u64 = match db(meta.get(META_URUTAN_TRANSAKSI))? {
                Some(nilai) => nilai.value().parse().unwrap_or(0),
                None => 0,
            };

            let mut tabel_transaksi = db(tulis.open_table(TABEL_TRANSAKSI))?;
            let mut tabel_urut = db(tulis.open_table(TABEL_TRANSAKSI_URUT))?;
            let mut tabel_alamat = db(tulis.open_table(TABEL_ALAMAT))?;

            for (posisi, transaksi) in blok.daftar_transaksi.iter().enumerate() {
                urutan += 1;

                let catatan = CatatanTransaksi {
                    transaksi: transaksi.clone(),
                    blok: blok.indeks,
                    posisi,
                    waktu: blok.waktu_dibuat,
                    urutan,
                };

                let json = serde_json::to_string(&catatan)
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
                db(tabel_transaksi.insert(transaksi.hash.as_str(), json.as_str()))?;
                db(tabel_urut.insert(urutan, transaksi.hash.as_str()))?;

                // Indeks riwayat untuk pengirim (bila ada) dan penerima.
                if !transaksi.pengirim.is_empty() {
                    let rujukan = RujukanTransaksi {
                        hash: transaksi.hash.clone(),
                        blok: blok.indeks,
                        posisi,
                        waktu: blok.waktu_dibuat,
                        keluar: true,
                        jumlah: transaksi.jumlah,
                        lawan: transaksi.penerima.clone(),
                    };
                    tambah_rujukan(&mut tabel_alamat, &transaksi.pengirim, rujukan)?;
                }

                let rujukan_masuk = RujukanTransaksi {
                    hash: transaksi.hash.clone(),
                    blok: blok.indeks,
                    posisi,
                    waktu: blok.waktu_dibuat,
                    keluar: false,
                    jumlah: transaksi.jumlah,
                    lawan: transaksi.pengirim.clone(),
                };
                tambah_rujukan(&mut tabel_alamat, &transaksi.penerima, rujukan_masuk)?;
            }

            db(meta.insert(META_URUTAN_TRANSAKSI, urutan.to_string().as_str()))?;

            let mut tabel_akun = db(tulis.open_table(TABEL_AKUN))?;
            for (alamat, akun) in akun_terdampak {
                let json = serde_json::to_string(akun)
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
                db(tabel_akun.insert(alamat.as_str(), json.as_str()))?;
            }
        }

        db(tulis.commit())?;
        Ok(())
    }

    /// Memuat seluruh blok yang tersimpan, terurut berdasarkan ketinggian.
    pub fn muat_semua_blok(&self) -> Result<Vec<Blok>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_BLOK))?;

        let mut hasil = Vec::new();
        for entri in db(tabel.iter())? {
            let (_, nilai) = db(entri)?;
            hasil.push(decode_blok(nilai.value())?);
        }
        Ok(hasil)
    }

    /// Memuat satu blok berdasarkan ketinggian.
    pub fn muat_blok(&self, tinggi: u64) -> Result<Blok, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_BLOK))?;

        match db(tabel.get(tinggi))? {
            Some(nilai) => Ok(decode_blok(nilai.value())?),
            None => Err(GalatPenyimpanan::BlokTidakDitemukan(tinggi)),
        }
    }

    /// Mengambil catatan transaksi berdasarkan hash.
    pub fn muat_transaksi(&self, hash: &str) -> Result<Option<CatatanTransaksi>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_TRANSAKSI))?;

        match db(tabel.get(hash))? {
            Some(nilai) => {
                let catatan = serde_json::from_str(nilai.value())
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
                Ok(Some(catatan))
            }
            None => Ok(None),
        }
    }

    /// Mengambil sejumlah transaksi terbaru dengan paginasi berbasis nomor urut.
    pub fn muat_transaksi_terbaru(
        &self,
        batas: usize,
    ) -> Result<Vec<CatatanTransaksi>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel_urut = db(baca.open_table(TABEL_TRANSAKSI_URUT))?;
        let tabel_transaksi = db(baca.open_table(TABEL_TRANSAKSI))?;

        // Iterasi dilakukan maju lalu disimpan dalam buffer melingkar berukuran
        // `batas`. Ini menghindari ketergantungan pada `Iterator::rev()` milik
        // redb yang tidak mundur sebagaimana mestinya.
        let mut hasil: VecDeque<CatatanTransaksi> = VecDeque::with_capacity(batas.max(1));

        for entri in db(tabel_urut.iter())? {
            let (_, hash) = db(entri)?;
            if let Some(nilai) = db(tabel_transaksi.get(hash.value()))? {
                let catatan: CatatanTransaksi = serde_json::from_str(nilai.value())
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;

                if hasil.len() == batas {
                    hasil.pop_front();
                }
                hasil.push_back(catatan);
            }
        }

        // Urutan akhir: terbaru lebih dulu.
        Ok(hasil.into_iter().rev().collect())
    }

    /// Jumlah transaksi yang terindeks.
    pub fn jumlah_transaksi(&self) -> Result<u64, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_TRANSAKSI_URUT))?;
        db(tabel.len())
    }

    /// Mengambil data akun berdasarkan alamat.
    pub fn muat_akun(&self, alamat: &str) -> Result<Option<Akun>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_AKUN))?;

        match db(tabel.get(alamat))? {
            Some(nilai) => {
                let akun = serde_json::from_str(nilai.value())
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
                Ok(Some(akun))
            }
            None => Ok(None),
        }
    }

    /// Mengambil riwayat transaksi sebuah alamat, terbaru lebih dulu.
    pub fn muat_riwayat_alamat(
        &self,
        alamat: &str,
    ) -> Result<Vec<RujukanTransaksi>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_ALAMAT))?;

        match db(tabel.get(alamat))? {
            Some(nilai) => {
                let mut riwayat: Vec<RujukanTransaksi> = serde_json::from_str(nilai.value())
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
                riwayat.sort_by(|a, b| b.blok.cmp(&a.blok).then_with(|| b.posisi.cmp(&a.posisi)));
                Ok(riwayat)
            }
            None => Ok(Vec::new()),
        }
    }

    /// Menyimpan antrean mempool agar dapat dipulihkan setelah restart.
    pub fn simpan_mempool(&self, entri: &[EntriMempool]) -> Result<(), GalatPenyimpanan> {
        let tulis = db(self.db.begin_write())?;
        {
            let mut tabel = db(tulis.open_table(TABEL_MEMPOOL))?;
            // Bersihkan isi lama agar tidak ada entri yang menggantung.
            let kunci_lama: Vec<String> = db(tabel.iter())?
                .filter_map(|e| e.ok().map(|(k, _)| k.value().to_string()))
                .collect();
            for kunci in kunci_lama {
                db(tabel.remove(kunci.as_str()))?;
            }

            for item in entri {
                let json = serde_json::to_string(item)
                    .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
                db(tabel.insert(item.transaksi.hash.as_str(), json.as_str()))?;
            }
        }
        db(tulis.commit())?;
        Ok(())
    }

    /// Memuat antrean mempool yang tersimpan.
    pub fn muat_mempool(&self) -> Result<Vec<EntriMempool>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_MEMPOOL))?;

        let mut hasil = Vec::new();
        for entri in db(tabel.iter())? {
            let (_, nilai) = db(entri)?;
            let item = serde_json::from_str(nilai.value())
                .map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
            hasil.push(item);
        }
        Ok(hasil)
    }

    /// Membangun ulang seluruh indeks turunan dari tabel blok otoritatif.
    ///
    /// Dipakai saat indeks rusak, setelah perubahan format indeks, atau sebagai
    /// prosedur pemulihan manual (`nusachain --bangun-ulang-indeks`).
    pub fn bangun_ulang_indeks(
        &self,
        rantai: &nusachain_core::rantai::RantaiBlok,
    ) -> Result<(), GalatPenyimpanan> {
        // 1. Kosongkan seluruh tabel turunan dan reset nomor urut transaksi.
        let tulis = db(self.db.begin_write())?;
        {
            kosongkan_tabel_teks(&tulis, TABEL_TRANSAKSI)?;
            kosongkan_tabel_angka(&tulis, TABEL_TRANSAKSI_URUT)?;
            kosongkan_tabel_teks(&tulis, TABEL_AKUN)?;
            kosongkan_tabel_teks(&tulis, TABEL_ALAMAT)?;

            let mut meta = db(tulis.open_table(TABEL_META))?;
            db(meta.insert(META_URUTAN_TRANSAKSI, "0"))?;
        }
        db(tulis.commit())?;

        // 2. Putar ulang rantai dari genesis, tulis ulang blok beserta indeksnya.
        let mut buku_besar = StatusBukuBesar::baru();

        for blok in &rantai.daftar_blok {
            buku_besar.terapkan_blok(blok)?;
            let akun_terdampak = kumpulkan_akun_terdampak(&buku_besar, blok);
            self.simpan_blok(blok, &akun_terdampak)?;
        }

        Ok(())
    }

    /// Metadata rantai yang tersimpan.
    pub fn muat_meta(&self) -> Result<HashMap<String, String>, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let tabel = db(baca.open_table(TABEL_META))?;

        let mut hasil = HashMap::new();
        for entri in db(tabel.iter())? {
            let (kunci, nilai) = db(entri)?;
            hasil.insert(kunci.value().to_string(), nilai.value().to_string());
        }
        Ok(hasil)
    }

    /// Ketinggian blok tertinggi yang tersimpan.
    pub fn tinggi_tersimpan(&self) -> Result<Option<u64>, GalatPenyimpanan> {
        let meta = self.muat_meta()?;
        Ok(meta.get(META_TINGGI).and_then(|v| v.parse().ok()))
    }

    /// Statistik ringkas isi basis data.
    pub fn statistik(&self) -> Result<StatistikPenyimpanan, GalatPenyimpanan> {
        let baca = db(self.db.begin_read())?;
        let jumlah_blok = db(db(baca.open_table(TABEL_BLOK))?.len())?;
        let jumlah_transaksi = db(db(baca.open_table(TABEL_TRANSAKSI_URUT))?.len())?;
        let jumlah_akun = db(db(baca.open_table(TABEL_AKUN))?.len())?;
        let ukuran_berkas = std::fs::metadata(&self.jalur).map(|m| m.len()).unwrap_or(0);

        Ok(StatistikPenyimpanan {
            jumlah_blok,
            jumlah_transaksi,
            jumlah_akun,
            ukuran_berkas,
        })
    }

    /// Menghapus seluruh isi basis data (dipakai pengujian dan reset manual).
    pub fn kosongkan(&self) -> Result<(), GalatPenyimpanan> {
        let tulis = db(self.db.begin_write())?;
        {
            kosongkan_tabel_angka(&tulis, TABEL_BLOK)?;
            kosongkan_tabel_teks(&tulis, TABEL_TRANSAKSI)?;
            kosongkan_tabel_angka(&tulis, TABEL_TRANSAKSI_URUT)?;
            kosongkan_tabel_teks(&tulis, TABEL_AKUN)?;
            kosongkan_tabel_teks(&tulis, TABEL_ALAMAT)?;
            kosongkan_tabel_teks(&tulis, TABEL_MEMPOOL)?;
            kosongkan_tabel_teks(&tulis, TABEL_META)?;
        }
        db(tulis.commit())?;
        Ok(())
    }
}

/// Mengumpulkan akun yang berubah karena sebuah blok.
///
/// Dipakai agar penulisan ke tabel `akun` hanya menyentuh akun yang benar-benar
/// terdampak, bukan seluruh isi buku besar.
pub fn kumpulkan_akun_terdampak(
    buku_besar: &StatusBukuBesar,
    blok: &Blok,
) -> HashMap<String, Akun> {
    let mut hasil = HashMap::new();

    for transaksi in &blok.daftar_transaksi {
        for alamat in [&transaksi.pengirim, &transaksi.penerima] {
            if alamat.is_empty() || hasil.contains_key(alamat) {
                continue;
            }
            if let Some(akun) = buku_besar.ambil_akun(alamat) {
                hasil.insert(alamat.clone(), akun.clone());
            }
        }
    }

    hasil
}

/// Mengosongkan tabel yang memakai kunci teks.
fn kosongkan_tabel_teks(
    tulis: &redb::WriteTransaction,
    def: TableDefinition<&str, &str>,
) -> Result<(), GalatPenyimpanan> {
    let mut tabel = db(tulis.open_table(def))?;
    let kunci: Vec<String> = db(tabel.iter())?
        .filter_map(|entri| entri.ok().map(|(k, _)| k.value().to_string()))
        .collect();

    for k in kunci {
        db(tabel.remove(k.as_str()))?;
    }
    Ok(())
}

/// Mengosongkan tabel yang memakai kunci angka.
fn kosongkan_tabel_angka<V>(
    tulis: &redb::WriteTransaction,
    def: TableDefinition<u64, V>,
) -> Result<(), GalatPenyimpanan>
where
    V: redb::Value + 'static,
{
    let mut tabel = db(tulis.open_table(def))?;
    let kunci: Vec<u64> = db(tabel.iter())?
        .filter_map(|entri| entri.ok().map(|(k, _)| k.value()))
        .collect();

    for k in kunci {
        db(tabel.remove(k))?;
    }
    Ok(())
}

/// Menambahkan satu rujukan transaksi ke riwayat sebuah alamat.
fn tambah_rujukan(
    tabel: &mut redb::Table<&str, &str>,
    alamat: &str,
    rujukan: RujukanTransaksi,
) -> Result<(), GalatPenyimpanan> {
    let mut daftar: Vec<RujukanTransaksi> = match db(tabel.get(alamat))? {
        Some(nilai) => serde_json::from_str(nilai.value()).unwrap_or_default(),
        None => Vec::new(),
    };
    daftar.push(rujukan);

    let json =
        serde_json::to_string(&daftar).map_err(|e| GalatPenyimpanan::Serialisasi(e.to_string()))?;
    db(tabel.insert(alamat, json.as_str()))?;
    Ok(())
}

/// Waktu mikro untuk nama berkas sementara.
fn waktu_mikro() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_micros())
        .unwrap_or(0)
}

#[cfg(test)]
mod uji_penyimpanan {
    use super::*;
    use nusachain_core::konsensus::MesinKonsensus;
    use nusachain_core::transaksi::Transaksi;

    /// Menambang blok sederhana di atas hash sebelumnya, tanpa memvalidasi
    /// aturan konsensus tingkat rantai. Cukup untuk menguji lapisan penyimpanan.
    fn blok_uji(indeks: u64, sebelumnya: &str, waktu: i64, penerima: &str) -> Blok {
        // Jumlah divariasikan agar hash setiap transaksi berbeda; dua transaksi
        // dengan isi identik memang akan memiliki hash yang sama.
        let hadiah = Transaksi::buat_hadiah(indeks, penerima, 1_000 + indeks);
        let sinyal = std::sync::atomic::AtomicBool::new(false);
        MesinKonsensus::tambang_blok(
            indeks,
            sebelumnya.to_string(),
            vec![hadiah],
            1,
            waktu,
            &sinyal,
        )
        .expect("penambangan uji berhasil")
    }

    #[test]
    fn blok_tersimpan_dapat_dibaca_kembali() {
        let penyimpanan = Penyimpanan::sementara().expect("basis data sementara");
        let blok = blok_uji(0, &"0".repeat(64), 1_700_000_000, &"a".repeat(64));

        penyimpanan
            .simpan_blok(&blok, &HashMap::new())
            .expect("simpan blok");

        let dimuat = penyimpanan.muat_blok(0).expect("muat blok");
        assert_eq!(dimuat.hash, blok.hash);
        assert_eq!(dimuat.indeks, 0);
        assert_eq!(penyimpanan.tinggi_tersimpan().expect("tinggi"), Some(0));
    }

    #[test]
    fn transaksi_terbaru_unik_dan_urut_menurun() {
        let penyimpanan = Penyimpanan::sementara().expect("basis data sementara");
        let penerima = "b".repeat(64);
        let mut sebelumnya = "0".repeat(64);

        // Tiga blok, masing-masing berisi satu transaksi hadiah.
        for indeks in 0..3u64 {
            let blok = blok_uji(
                indeks,
                &sebelumnya,
                1_700_000_000 + indeks as i64,
                &penerima,
            );
            penyimpanan
                .simpan_blok(&blok, &HashMap::new())
                .expect("simpan blok");
            sebelumnya = blok.hash;
        }

        let terbaru = penyimpanan.muat_transaksi_terbaru(3).expect("muat");
        assert_eq!(terbaru.len(), 3);

        // Setiap baris harus merujuk transaksi berbeda dan blok menurun.
        let hash: Vec<&str> = terbaru.iter().map(|c| c.transaksi.hash.as_str()).collect();
        assert_eq!(
            hash.iter().collect::<std::collections::HashSet<_>>().len(),
            3,
            "hash transaksi tidak boleh berulang"
        );
        assert_eq!(terbaru[0].blok, 2, "blok terbaru harus lebih dulu");
        assert_eq!(terbaru[2].blok, 0);
    }

    #[test]
    fn bangun_ulang_indeks_idempoten() {
        let penyimpanan = Penyimpanan::sementara().expect("basis data sementara");

        // Rantai dua blok yang sah: genesis lalu satu blok berisi hadiah.
        let mut rantai = nusachain_core::rantai::RantaiBlok::baru();
        let genesis = rantai.blok_terakhir().expect("genesis").clone();
        let waktu = genesis.waktu_dibuat + 12;
        let penerima = "c".repeat(64);
        let hadiah = Transaksi::buat_hadiah(1, &penerima, 1_000);
        let sinyal = std::sync::atomic::AtomicBool::new(false);

        let blok = MesinKonsensus::tambang_blok(
            1,
            genesis.hash.clone(),
            vec![hadiah],
            nusachain_core::konstanta::KESULITAN_GENESIS,
            waktu,
            &sinyal,
        )
        .expect("tambang blok kedua");
        rantai.tambah_blok(blok.clone(), waktu).expect("blok sah");

        penyimpanan
            .simpan_blok(&genesis, &HashMap::new())
            .expect("simpan genesis");
        penyimpanan
            .simpan_blok(&blok, &HashMap::new())
            .expect("simpan blok");

        // Dua kali berturut-turut: hasilnya harus tetap satu transaksi.
        penyimpanan.bangun_ulang_indeks(&rantai).expect("bangun ulang");
        penyimpanan.bangun_ulang_indeks(&rantai).expect("bangun ulang lagi");

        assert_eq!(penyimpanan.jumlah_transaksi().expect("hitung"), 1);
        assert_eq!(penyimpanan.tinggi_tersimpan().expect("tinggi"), Some(1));

        let riwayat = penyimpanan.muat_riwayat_alamat(&penerima).expect("riwayat");
        assert_eq!(riwayat.len(), 1, "indeks alamat tidak boleh berlipat");
    }
}
