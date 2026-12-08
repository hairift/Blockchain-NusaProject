//! Kerangka aplikasi: sisi navigasi, bilah atas, dan area isi.
//!
//! Sisi navigasi memuat logo yang dipusatkan, kartu jaringan, dan kelompok menu.
//! Bilah atas memuat remah roti, pemicu pencarian global, dan pengalih tema.
//! Semua tautan internal memakai navigasi sisi klien agar tidak memuat ulang
//! halaman.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::Outlet;
use leptos_router::hooks::use_location;

use crate::api;
use crate::dom;
use crate::format;
use crate::komponen::elemen::Tautan;
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::palet::Palet;
use crate::komponen::toast::WadhahToast;
use crate::realtime::Realtime;

/// Satu bagian remah roti.
struct Remah {
    /// Label yang ditampilkan.
    label: String,
    /// Tautan bila bagian ini dapat diklik.
    tautan: Option<String>,
}

/// Menyusun remah roti dari jalur saat ini.
fn remah_untuk(jalur: &str) -> Vec<Remah> {
    let bagian: Vec<&str> = jalur.split('/').filter(|s| !s.is_empty()).collect();

    let pertama = |label: &str, tautan: &str| Remah {
        label: label.to_string(),
        tautan: Some(tautan.to_string()),
    };

    match bagian.as_slice() {
        [] => vec![Remah {
            label: "Dasbor".to_string(),
            tautan: None,
        }],
        ["blok"] => vec![Remah {
            label: "Blok".to_string(),
            tautan: None,
        }],
        ["blok", tinggi] => vec![
            pertama("Blok", "/blok"),
            Remah {
                label: format!("Blok #{tinggi}"),
                tautan: None,
            },
        ],
        ["transaksi"] => vec![Remah {
            label: "Transaksi".to_string(),
            tautan: None,
        }],
        ["transaksi", hash] => vec![
            pertama("Transaksi", "/transaksi"),
            Remah {
                label: format::hash_pendek(hash),
                tautan: None,
            },
        ],
        ["akun", alamat] => vec![
            Remah {
                label: "Akun".to_string(),
                tautan: None,
            },
            Remah {
                label: format::alamat_pendek(alamat),
                tautan: None,
            },
        ],
        ["dompet", ..] => vec![Remah {
            label: "Dompet".to_string(),
            tautan: None,
        }],
        ["pengembang", ..] => vec![Remah {
            label: "Portal Pengembang".to_string(),
            tautan: None,
        }],
        ["jaringan", ..] => vec![Remah {
            label: "Jaringan".to_string(),
            tautan: None,
        }],
        ["tentang", ..] => vec![Remah {
            label: "Tentang".to_string(),
            tautan: None,
        }],
        lain => vec![Remah {
            label: lain.join("/"),
            tautan: None,
        }],
    }
}

/// Satu butir menu sisi navigasi dengan penanda aktif otomatis.
#[component]
fn ItemNav(
    /// Alamat tujuan.
    #[prop(into)]
    jalur: String,
    /// Label menu.
    #[prop(into)]
    label: String,
    /// Data jalur ikon.
    #[prop(into)]
    ikon: String,
    /// Angka kecil di kanan menu.
    #[prop(optional, into)]
    lencana: Option<String>,
    /// Cocokkan jalur secara persis, bukan sebagai awalan.
    #[prop(optional)]
    tepat: bool,
) -> impl IntoView {
    let lokasi = use_location();
    let jalur_aktif = jalur.clone();

    let aktif = Signal::derive(move || {
        let sekarang = lokasi.pathname.get();
        if tepat {
            sekarang == jalur_aktif
        } else {
            sekarang == jalur_aktif || sekarang.starts_with(&format!("{jalur_aktif}/"))
        }
    });

    view! {
        <Tautan jalur=jalur kelas="nav-item" aktif=aktif>
            <Ikon jalur=ikon ukuran=15 />
            <span>{label}</span>
            {lencana.map(|teks| view! { <span class="nav-lencana">{teks}</span> })}
        </Tautan>
    }
}

/// Kerangka utama aplikasi.
#[component]
pub fn TataLetak() -> impl IntoView {
    let tema = use_context::<RwSignal<String>>().expect("sinyal tema belum disediakan");
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");

    let lokasi = use_location();
    let buka_palet = RwSignal::new(false);
    let sisi_terbuka = RwSignal::new(false);

    let ringkasan = LocalResource::new(move || {
        let _ = realtime.versi.get();
        async move { api::ringkasan().await }
    });

    // Tutup laci navigasi setiap kali jalur berubah.
    Effect::new(move |_| {
        let _ = lokasi.pathname.get();
        sisi_terbuka.set(false);
    });

    // Pintasan papan tuts untuk membuka pencarian global.
    let pendengar = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if (ev.ctrl_key() || ev.meta_key()) && ev.key().eq_ignore_ascii_case("k") {
            ev.prevent_default();
            buka_palet.update(|buka| *buka = !*buka);
        }
    });
    on_cleanup(move || drop(pendengar));

    let ganti_tema = move |_| {
        let baru = if tema.get_untracked() == "gelap" {
            "terang"
        } else {
            "gelap"
        };
        tema.set(baru.to_string());
        dom::simpan_lokal(dom::KUNCI_TEMA, baru);
        dom::terapkan_tema(baru);
    };

    let label_tema = move || {
        if tema.get() == "gelap" {
            "Aktifkan mode terang"
        } else {
            "Aktifkan mode gelap"
        }
    };

    view! {
        <div class="aplikasi">
            <a class="lewati-ke-isi" href="#isi-utama">"Lewati ke isi"</a>

            <div
                class="tirai"
                class:tampil=move || sisi_terbuka.get()
                on:click=move |_| sisi_terbuka.set(false)
            ></div>

            <aside class=move || {
                if sisi_terbuka.get() { "sisi terbuka" } else { "sisi" }
            }>
                <div class="sisi-kepala">
                    <Tautan jalur="/" kelas="merek">
                        <img
                            class="merek-ikon"
                            src="/ikon-nusachain.png"
                            alt="NusaChain"
                            width="26"
                            height="26"
                        />
                        <span class="merek-teks">"Nusa"<b>"Chain"</b></span>
                    </Tautan>
                </div>

                <div class="sisi-jaringan">
                    <div class="jaringan-kartu">
                        <div class="jaringan-label">
                            <span class=move || {
                                if realtime.terhubung.get() { "titik hidup" } else { "titik mati" }
                            }></span>
                            <span class="jaringan-nama">
                                {move || {
                                    ringkasan
                                        .get()
                                        .and_then(|hasil| hasil.ok())
                                        .map(|data| data.id_jaringan)
                                        .unwrap_or_else(|| "NusaChain".to_string())
                                }}
                            </span>
                        </div>
                        <span class="jaringan-tinggi">
                            {move || {
                                match ringkasan.get().and_then(|hasil| hasil.ok()) {
                                    Some(data) => format!("#{}", format::angka(data.tinggi)),
                                    None => "#—".to_string(),
                                }
                            }}
                        </span>
                    </div>
                </div>

                <nav class="navigasi" aria-label="Navigasi utama">
                    <div class="nav-judul">"Jelajahi"</div>
                    <ItemNav jalur="/" label="Dasbor" ikon=ikon::DASBOR tepat=true />
                    <ItemNav jalur="/blok" label="Blok" ikon=ikon::BLOK />
                    <ItemNav jalur="/transaksi" label="Transaksi" ikon=ikon::TRANSAKSI />

                    <div class="nav-judul">"Perangkat"</div>
                    <ItemNav jalur="/dompet" label="Dompet" ikon=ikon::DOMPET />
                    <ItemNav jalur="/pengembang" label="Portal Pengembang" ikon=ikon::PENGEMBANG />

                    <div class="nav-judul">"Jaringan"</div>
                    <ItemNav jalur="/jaringan" label="Statistik Node" ikon=ikon::JARINGAN />
                    <ItemNav jalur="/tentang" label="Tentang" ikon=ikon::INFO />
                </nav>

                <div class="sisi-kaki">
                    <div class="status-node">
                        <span>"Realtime"</span>
                        <strong>
                            {move || if realtime.terhubung.get() { "terhubung" } else { "terputus" }}
                        </strong>
                    </div>
                    <div class="sisi-versi">
                        <span>{move || {
                            ringkasan
                                .get()
                                .and_then(|hasil| hasil.ok())
                                .map(|data| format!("v{}", data.versi))
                                .unwrap_or_else(|| "v—".to_string())
                        }}</span>
                        <span>"testnet"</span>
                    </div>
                </div>
            </aside>

            <main class="utama">
                <header class="bilah-atas">
                    <button
                        type="button"
                        class="tombol-ikon tombol-menu"
                        aria-label="Buka navigasi"
                        on:click=move |_| sisi_terbuka.update(|buka| *buka = !*buka)
                    >
                        <Ikon jalur=ikon::MENU ukuran=16 />
                    </button>

                    <nav class="remah" aria-label="Remah roti">
                        {move || {
                            let daftar = remah_untuk(&lokasi.pathname.get());
                            let jumlah = daftar.len();
                            daftar
                                .into_iter()
                                .enumerate()
                                .map(|(indeks, bagian)| {
                                    let akhir = indeks + 1 == jumlah;
                                    let isi = match bagian.tautan {
                                        Some(tautan) => {
                                            view! { <Tautan jalur=tautan>{bagian.label}</Tautan> }
                                                .into_any()
                                        }
                                        None => {
                                            view! { <span class="kini">{bagian.label}</span> }
                                                .into_any()
                                        }
                                    };
                                    let pemisah = if akhir {
                                        None
                                    } else {
                                        Some(view! { <span class="pemisah">"/"</span> })
                                    };
                                    view! { {isi} {pemisah} }
                                })
                                .collect_view()
                        }}
                    </nav>

                    <button
                        type="button"
                        class="pemicu-cari"
                        aria-label="Cari blok, transaksi, atau alamat"
                        on:click=move |_| buka_palet.set(true)
                    >
                        <Ikon jalur=ikon::CARI ukuran=14 />
                        <span>"Cari blok, transaksi, alamat…"</span>
                        <kbd>"⌘K"</kbd>
                    </button>

                    <div class="aksi-atas">
                        <button
                            type="button"
                            class="tombol-ikon"
                            title=label_tema
                            aria-label=label_tema
                            on:click=ganti_tema
                        >
                            {move || {
                                let jalur = if tema.get() == "gelap" {
                                    ikon::MATAHARI
                                } else {
                                    ikon::BULAN
                                };
                                view! { <Ikon jalur=jalur ukuran=16 /> }
                            }}
                        </button>
                        <Tautan jalur="/dompet" kelas="tombol tombol-hantu tombol-kecil">
                            <Ikon jalur=ikon::DOMPET ukuran=14 />
                            <span>"Dompet"</span>
                        </Tautan>
                    </div>
                </header>

                <div class="isi" id="isi-utama">
                    <Outlet />
                </div>
            </main>

            <Palet buka=buka_palet />
            <WadhahToast />
        </div>
    }
}
