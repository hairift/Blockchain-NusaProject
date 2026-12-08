//! Klien HTTP untuk API NusaChain versi 1.
//!
//! Seluruh endpoint memakai amplop respons yang sama (`sukses`, `data`, `meta`,
//! `galat`). Modul ini mengubah amplop tersebut menjadi [`Hasil`] agar lapisan
//! tampilan tidak perlu memeriksa status HTTP secara manual dan cukup
//! menampilkan pesan galat yang sudah berbahasa Indonesia dari node.

use gloo_net::http::Request;
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::model::{
    AktivitasJam, Amplop, Blok, BuktiMerkle, CatatanTransaksi, GalatApi, HasilPencarian, IndeksApi,
    InfoAkun, IsiMempool, Kesehatan, Meta, ResponFaucet, RingkasBlok, Ringkasan, StatistikJaringan,
    Transaksi,
};

/// Awalan seluruh endpoint versi 1.
const AWALAN: &str = "/api/v1";

/// Panjang maksimum potongan badan respons yang ikut ditampilkan pada galat.
const PANJANG_CUPLIKAN: usize = 160;

/// Hasil operasi API.
pub type Hasil<T> = Result<T, GalatJaringan>;

/// Galat yang mungkin muncul saat berkomunikasi dengan node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalatJaringan {
    /// Node tidak dapat dihubungi sama sekali.
    TidakTerhubung(String),
    /// Node membalas dengan galat domain yang sudah terstruktur.
    Api {
        /// Kode galat yang stabil.
        kode: String,
        /// Pesan berbahasa Indonesia.
        pesan: String,
    },
    /// Balasan node tidak sesuai skema yang diharapkan.
    Format(String),
}

impl GalatJaringan {
    /// Pesan siap tampil untuk pengguna.
    pub fn pesan(&self) -> String {
        match self {
            Self::TidakTerhubung(detail) => format!(
                "Tidak dapat menghubungi node NusaChain. Pastikan node berjalan di alamat ini. ({detail})"
            ),
            Self::Api { pesan, .. } => pesan.clone(),
            Self::Format(detail) => {
                format!("Balasan node tidak dapat dibaca. Ini biasanya berarti versi node dan antarmuka berbeda. ({detail})")
            }
        }
    }

    /// Kode galat ringkas untuk ditampilkan sebagai lencana.
    pub fn kode(&self) -> &str {
        match self {
            Self::TidakTerhubung(_) => "TIDAK_TERHUBUNG",
            Self::Api { kode, .. } => kode,
            Self::Format(_) => "FORMAT_TIDAK_SESUAI",
        }
    }
}

/// Memotong badan respons agar pesan galat tetap terbaca.
fn cuplikan(teks: &str) -> String {
    let rapi = teks.split_whitespace().collect::<Vec<_>>().join(" ");
    if rapi.chars().count() <= PANJANG_CUPLIKAN {
        rapi
    } else {
        let potong: String = rapi.chars().take(PANJANG_CUPLIKAN).collect();
        format!("{potong}…")
    }
}

/// Mengurai amplop respons menjadi pasangan data dan metadata.
async fn urai<T: DeserializeOwned>(respon: gloo_net::http::Response) -> Hasil<(T, Option<Meta>)> {
    let teks = respon
        .text()
        .await
        .map_err(|galat| GalatJaringan::Format(galat.to_string()))?;

    let amplop: Amplop<T> = serde_json::from_str(&teks)
        .map_err(|galat| GalatJaringan::Format(format!("{} — {}", galat, cuplikan(&teks))))?;

    if amplop.sukses {
        let data = amplop.data.ok_or_else(|| {
            GalatJaringan::Format("node melaporkan sukses tetapi tanpa data".to_string())
        })?;
        Ok((data, amplop.meta))
    } else {
        let galat = amplop.galat.unwrap_or(GalatApi {
            kode: "GALAT_TANPA_DETAIL".to_string(),
            pesan: "Node membalas kegagalan tanpa keterangan.".to_string(),
        });
        Err(GalatJaringan::Api {
            kode: galat.kode,
            pesan: galat.pesan,
        })
    }
}

/// Mengirim permintaan GET dan mengambil data saja.
async fn ambil<T: DeserializeOwned>(jalur: &str) -> Hasil<T> {
    let alamat = format!("{AWALAN}{jalur}");
    let respon = Request::get(&alamat)
        .send()
        .await
        .map_err(|galat| GalatJaringan::TidakTerhubung(galat.to_string()))?;

    urai(respon).await.map(|(data, _)| data)
}

/// Mengirim permintaan GET dan mengambil data beserta metadata paginasi.
async fn ambil_halaman<T: DeserializeOwned>(jalur: &str) -> Hasil<(Vec<T>, Option<Meta>)> {
    let alamat = format!("{AWALAN}{jalur}");
    let respon = Request::get(&alamat)
        .send()
        .await
        .map_err(|galat| GalatJaringan::TidakTerhubung(galat.to_string()))?;

    urai(respon).await
}

/// Mengirim permintaan POST berisi JSON dan mengambil data hasilnya.
async fn kirim<T: DeserializeOwned, B: Serialize>(jalur: &str, muatan: &B) -> Hasil<T> {
    let alamat = format!("{AWALAN}{jalur}");
    let permintaan = Request::post(&alamat)
        .json(muatan)
        .map_err(|galat| GalatJaringan::Format(galat.to_string()))?;

    let respon = permintaan
        .send()
        .await
        .map_err(|galat| GalatJaringan::TidakTerhubung(galat.to_string()))?;

    urai(respon).await.map(|(data, _)| data)
}

// ------------------------------------------------------------ baca: status --

/// Ringkasan kondisi rantai.
pub async fn ringkasan() -> Hasil<Ringkasan> {
    ambil("/ringkasan").await
}

/// Statistik jaringan lengkap.
pub async fn statistik_jaringan() -> Hasil<StatistikJaringan> {
    ambil("/jaringan").await
}

/// Metadata API: daftar endpoint dan batas laju yang berlaku.
pub async fn indeks_api() -> Hasil<IndeksApi> {
    ambil("").await
}

/// Pemeriksaan kesehatan node.
pub async fn kesehatan() -> Hasil<Kesehatan> {
    ambil("/health").await
}

/// Aktivitas transaksi dan blok per jam.
pub async fn aktivitas(jam: u32) -> Hasil<Vec<AktivitasJam>> {
    ambil(&format!("/aktivitas?jam={jam}")).await
}

// -------------------------------------------------------------- baca: blok --

/// Daftar blok terbaru, terbaru lebih dulu.
pub async fn daftar_blok(
    halaman: usize,
    per_halaman: usize,
) -> Hasil<(Vec<RingkasBlok>, Option<Meta>)> {
    ambil_halaman(&format!(
        "/blok?halaman={halaman}&per_halaman={per_halaman}"
    ))
    .await
}

/// Detail satu blok beserta seluruh transaksinya.
pub async fn blok(tinggi: u64) -> Hasil<Blok> {
    ambil(&format!("/blok/{tinggi}")).await
}

/// Bukti inklusi Merkle untuk satu transaksi dalam blok.
pub async fn bukti_merkle(tinggi: u64, posisi: usize) -> Hasil<BuktiMerkle> {
    ambil(&format!("/blok/{tinggi}/bukti/{posisi}")).await
}

// -------------------------------------------------------- baca: transaksi --

/// Daftar transaksi terkonfirmasi, terbaru lebih dulu.
pub async fn daftar_transaksi(
    halaman: usize,
    per_halaman: usize,
) -> Hasil<(Vec<CatatanTransaksi>, Option<Meta>)> {
    ambil_halaman(&format!(
        "/transaksi?halaman={halaman}&per_halaman={per_halaman}"
    ))
    .await
}

/// Detail satu transaksi berdasarkan hash.
pub async fn transaksi(hash: &str) -> Hasil<CatatanTransaksi> {
    ambil(&format!("/transaksi/{hash}")).await
}

/// Isi antrean mempool saat ini.
pub async fn mempool() -> Hasil<IsiMempool> {
    ambil("/mempool").await
}

// -------------------------------------------------------------- baca: akun --

/// Informasi akun beserta riwayat transaksinya.
pub async fn akun(alamat: &str) -> Hasil<InfoAkun> {
    ambil(&format!("/akun/{alamat}")).await
}

// --------------------------------------------------------------- pencarian --

/// Pencarian global: blok, transaksi, atau akun.
pub async fn cari(kueri: &str) -> Hasil<HasilPencarian> {
    let disandi = js_sys::encode_uri_component(kueri)
        .as_string()
        .unwrap_or_default();
    ambil(&format!("/cari?q={disandi}")).await
}

// ------------------------------------------------------------------- tulis --

/// Mengirim transaksi yang sudah ditandatangani ke mempool node.
///
/// Menerima tipe apa pun yang dapat diserialisasi karena transaksi dibentuk
/// memakai tipe inti (`nusachain_core::transaksi::Transaksi`) agar encoding dan
/// tanda tangannya identik dengan yang dipakai node.
pub async fn kirim_transaksi<T: Serialize>(transaksi: &T) -> Hasil<Transaksi> {
    kirim("/transaksi", transaksi).await
}

/// Menambang satu blok.
pub async fn tambang(alamat_penambang: Option<&str>) -> Hasil<Blok> {
    let muatan = serde_json::json!({ "alamat_penambang": alamat_penambang });
    kirim("/tambang", &muatan).await
}

/// Mengklaim koin uji coba dari faucet testnet.
pub async fn faucet(alamat: &str) -> Hasil<ResponFaucet> {
    kirim("/faucet", &serde_json::json!({ "alamat": alamat })).await
}

/// Mengaktifkan atau mematikan penambang otomatis node.
pub async fn penambangan_otomatis(aktif: bool) -> Hasil<serde_json::Value> {
    kirim(
        "/penambangan-otomatis",
        &serde_json::json!({ "aktif": aktif }),
    )
    .await
}
