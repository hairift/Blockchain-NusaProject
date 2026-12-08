//! Potongan antarmuka yang dipakai berulang di banyak halaman.
//!
//! Komponen di sini sengaja tanpa state sendiri: seluruh data masuk lewat prop
//! dan seluruh aksi keluar lewat callback. Dengan begitu halaman tetap menjadi
//! satu-satunya tempat yang tahu cara memuat dan mengubah data.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::GalatJaringan;
use crate::dom;
use crate::format;
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::toast;

/// Wadah kartu dengan garis dan sudut membulat.
#[component]
pub fn Kartu(
    /// Kelas tambahan, misalnya `grid-2` pada pembungkus.
    #[prop(optional, into)]
    kelas: String,
    children: Children,
) -> impl IntoView {
    let kelas = format!("kartu {kelas}");

    view! { <section class=kelas>{children()}</section> }
}

/// Kepala kartu: judul, ikon opsional, dan slot aksi di sisi kanan.
#[component]
pub fn KepalaKartu(
    /// Judul kartu.
    #[prop(into)]
    judul: String,
    /// Data jalur ikon di samping judul.
    #[prop(optional, into)]
    ikon: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <header class="kartu-kepala">
            <div class="kartu-judul">
                {ikon.map(|jalur| view! { <Ikon jalur=jalur ukuran=15 /> })}
                <h2>{judul}</h2>
            </div>
            <div>{children()}</div>
        </header>
    }
}

/// Satu petak statistik.
#[component]
pub fn Stat(
    /// Label singkat di atas nilai.
    #[prop(into)]
    label: String,
    /// Nilai utama yang sudah diformat.
    #[prop(into)]
    nilai: String,
    /// Satuan kecil di samping nilai.
    #[prop(optional, into)]
    satuan: Option<String>,
    /// Keterangan tambahan di bawah nilai.
    #[prop(optional, into)]
    catatan: Option<String>,
    /// Data jalur ikon pada label.
    #[prop(optional, into)]
    ikon: Option<String>,
) -> impl IntoView {
    view! {
        <div class="stat">
            <div class="stat-label">
                {ikon.map(|jalur| view! { <Ikon jalur=jalur ukuran=13 /> })}
                <span>{label}</span>
            </div>
            <div class="stat-nilai">
                <span>{nilai}</span>
                {satuan.map(|teks| view! { <span class="satuan">{teks}</span> })}
            </div>
            {catatan.map(|teks| view! { <div class="stat-catatan">{teks}</div> })}
        </div>
    }
}

/// Lencana status berwarna.
#[component]
pub fn Lencana(
    /// Varian warna: `netral`, `aksen`, `sukses`, `bahaya`, `peringatan`, `info`.
    #[prop(optional, into)]
    jenis: Option<String>,
    children: Children,
) -> impl IntoView {
    let kelas = format!(
        "lencana lencana-{}",
        jenis.unwrap_or_else(|| "netral".to_string())
    );

    view! { <span class=kelas>{children()}</span> }
}

/// Teks monospace yang bisa disalin dengan satu klik.
#[component]
pub fn Hash(
    /// Nilai lengkap yang ditampilkan dan disalin.
    #[prop(into)]
    nilai: String,
    /// Tampilkan dalam bentuk terpotong.
    #[prop(optional)]
    pendek: bool,
) -> impl IntoView {
    let lengkap = nilai.clone();
    let judul = nilai.clone();
    let tampil = if pendek {
        format::hash_pendek(&nilai)
    } else {
        nilai.clone()
    };
    let kelas_teks = if pendek { "hash-pendek" } else { "" };
    let toko = toast::pakai_toast_opsional();

    let salin = move |_| {
        let teks = lengkap.clone();
        spawn_local(async move {
            let berhasil = dom::salin_ke_papan(&teks).await;
            if let Some(toko) = toko {
                if berhasil {
                    toko.sukses("Disalin ke papan klip");
                } else {
                    toko.galat("Peramban menolak akses papan klip");
                }
            }
        });
    };

    view! {
        <span class="hash" title=judul>
            <span class=kelas_teks>{tampil}</span>
            <button
                type="button"
                class="salin"
                title="Salin nilai lengkap"
                aria-label="Salin nilai lengkap"
                on:click=salin
            >
                <Ikon jalur=ikon::SALIN ukuran=13 />
            </button>
        </span>
    }
}

/// Fungsi navigasi sisi klien yang dipakai ulang antar tautan.
type Navigasi = std::rc::Rc<dyn Fn(&str, leptos_router::NavigateOptions)>;

/// Tautan internal yang memakai navigasi sisi klien.
///
/// Tetap dirender sebagai `<a href>` sungguhan agar dapat dibuka di tab baru,
/// tetapi klik biasa dicegat agar peramban tidak memuat ulang seluruh halaman.
#[component]
pub fn Tautan(
    /// Alamat tujuan.
    #[prop(into)]
    jalur: String,
    /// Kelas dasar elemen.
    #[prop(optional, into)]
    kelas: Option<String>,
    /// Penanda aktif; bila bernilai `true`, kelas `aktif` ditambahkan.
    #[prop(optional)]
    aktif: Option<Signal<bool>>,
    children: Children,
) -> impl IntoView {
    let navigasi: Navigasi = std::rc::Rc::new(use_navigate());
    let tujuan = jalur.clone();
    let dasar = kelas.unwrap_or_default();

    let kelas_akhir = move || {
        let menyala = aktif.map(|sinyal| sinyal.get()).unwrap_or(false);
        match (dasar.is_empty(), menyala) {
            (true, false) => None,
            (true, true) => Some("aktif".to_string()),
            (false, true) => Some(format!("{dasar} aktif")),
            (false, false) => Some(dasar.clone()),
        }
    };

    let klik = move |ev: web_sys::MouseEvent| {
        // Biarkan peramban menangani klik dengan tombol tambahan atau pengubah.
        if ev.button() != 0 || ev.ctrl_key() || ev.meta_key() || ev.shift_key() || ev.alt_key() {
            return;
        }
        ev.prevent_default();
        navigasi(&tujuan, leptos_router::NavigateOptions::default());
    };

    view! { <a href=jalur class=kelas_akhir on:click=klik>{children()}</a> }
}

/// Alamat akun dalam bentuk ringkas yang menuju halaman akun.
#[component]
pub fn Alamat(
    /// Alamat Ed25519 lengkap.
    #[prop(into)]
    alamat: String,
) -> impl IntoView {
    let tujuan = format!("/akun/{}", alamat);
    let judul = alamat.clone();
    let tampil = format::alamat_pendek(&alamat);

    view! {
        <Tautan jalur=tujuan kelas="hash">
            <span class="hash-pendek" title=judul>{tampil}</span>
        </Tautan>
    }
}

/// Kepala halaman dengan judul, keterangan, dan slot aksi.
#[component]
pub fn KepalaHalaman(
    /// Judul halaman.
    #[prop(into)]
    judul: String,
    /// Keterangan satu paragraf di bawah judul.
    #[prop(optional, into)]
    keterangan: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="kepala-halaman">
            <div class="judul">
                <h1>{judul}</h1>
                {keterangan.map(|teks| view! { <p class="keterangan">{teks}</p> })}
            </div>
            <div class="kepala-aksi">{children()}</div>
        </div>
    }
}

/// Kotak informasi berwarna untuk catatan penting.
#[component]
pub fn Pemberitahuan(
    /// Varian: `info`, `peringatan`, `bahaya`.
    #[prop(optional, into)]
    jenis: Option<String>,
    children: Children,
) -> impl IntoView {
    let kelas = format!(
        "pemberitahuan {}",
        jenis.unwrap_or_else(|| "info".to_string())
    );
    let jalur = match kelas.as_str() {
        "pemberitahuan bahaya" => ikon::GALAT,
        "pemberitahuan peringatan" => ikon::PERINGATAN,
        _ => ikon::INFO,
    };

    view! {
        <div class=kelas>
            <Ikon jalur=jalur ukuran=16 />
            <div>{children()}</div>
        </div>
    }
}

/// Keadaan kosong ketika belum ada data untuk ditampilkan.
#[component]
pub fn Kosong(
    /// Judul singkat.
    #[prop(into)]
    judul: String,
    /// Penjelasan mengapa data kosong dan apa langkah berikutnya.
    #[prop(into)]
    teks: String,
    /// Data jalur ikon.
    #[prop(optional, into)]
    ikon: Option<String>,
    /// Label tombol aksi.
    #[prop(optional, into)]
    aksi_label: Option<String>,
    /// Tujuan tombol aksi.
    #[prop(optional, into)]
    aksi_tautan: Option<String>,
) -> impl IntoView {
    let tombol = match (aksi_label, aksi_tautan) {
        (Some(label), Some(tujuan)) => Some(view! {
            <Tautan jalur=tujuan kelas="tombol tombol-hantu tombol-kecil">{label}</Tautan>
        }),
        _ => None,
    };

    view! {
        <div class="kosong">
            <div class="kosong-ikon">
                <Ikon jalur=ikon.unwrap_or_else(|| ikon::KOSONG.to_string()) ukuran=22 />
            </div>
            <p class="kosong-judul">{judul}</p>
            <p class="kosong-teks">{teks}</p>
            {tombol}
        </div>
    }
}

/// Kotak galat dengan tombol muat ulang.
#[component]
pub fn KotakGalat(
    /// Galat yang akan ditampilkan.
    #[prop(into)]
    galat: GalatJaringan,
) -> impl IntoView {
    let kode = galat.kode().to_string();
    let pesan = galat.pesan();

    view! {
        <div class="galat">
            <div class="galat-ikon">
                <Ikon jalur=ikon::GALAT ukuran=22 />
            </div>
            <p class="galat-judul">"Data gagal dimuat"</p>
            <p class="galat-teks">{pesan}</p>
            <div class="tumpuk" style="align-items: center">
                <Lencana jenis="bahaya">{kode}</Lencana>
                <button
                    type="button"
                    class="tombol tombol-hantu tombol-kecil"
                    on:click=|_| dom::muat_ulang_halaman()
                >
                    <Ikon jalur=ikon::MUAT_ULANG ukuran=13 />
                    <span>"Muat ulang"</span>
                </button>
            </div>
        </div>
    }
}

/// Rangka pemuatan berbentuk baris-baris.
#[component]
pub fn Rangka(
    /// Jumlah baris yang ditampilkan.
    #[prop(optional)]
    baris: Option<usize>,
) -> impl IntoView {
    let jumlah = baris.unwrap_or(4);
    let daftar = (0..jumlah).collect::<Vec<_>>();

    view! {
        <div class="tumpuk" aria-hidden="true">
            {daftar
                .into_iter()
                .map(|indeks| {
                    let lebar = if indeks % 3 == 0 { "82%" } else { "100%" };
                    view! { <div class="rangka" style=format!("width: {lebar}")></div> }
                })
                .collect_view()}
        </div>
    }
}

/// Wadah kisi dua kolom untuk rincian data.
#[component]
pub fn Rincian(children: Children) -> impl IntoView {
    view! { <div class="rincian">{children()}</div> }
}

/// Satu pasangan label dan nilai di dalam [`Rincian`].
#[component]
pub fn RincianItem(
    /// Label field.
    #[prop(into)]
    label: String,
    /// Tampilkan nilai dengan huruf monospace.
    #[prop(optional)]
    mono: bool,
    /// Nilai boleh memakai dua kolom.
    #[prop(optional)]
    penuh: bool,
    children: Children,
) -> impl IntoView {
    let mut kelas = String::from("rincian-item");
    if penuh {
        kelas.push_str(" penuh");
    }

    let kelas_nilai = if mono {
        "rincian-nilai mono"
    } else {
        "rincian-nilai"
    };

    view! {
        <div class=kelas>
            <div class="rincian-label">{label}</div>
            <div class=kelas_nilai>{children()}</div>
        </div>
    }
}
