//! Palet perintah: pencarian global dan navigasi cepat lewat papan tuts.
//!
//! Dibuka dengan `Ctrl+K` atau `⌘K`, atau lewat tombol pencarian di bilah atas.
//! Kueri kosong menampilkan tujuan navigasi; kueri berisi angka, hash, atau
//! alamat akan ditelusuri langsung ke rantai melalui API.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api;
use crate::dom;
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::toast::{self, ToastStore};
use crate::model::HasilPencarian;

/// Id elemen masukan, dipakai untuk memfokuskan kotak pencarian.
const ID_MASUKAN: &str = "palet-masukan";

/// Satu tujuan navigasi tetap pada palet.
struct Tujuan {
    /// Judul yang ditampilkan.
    label: &'static str,
    /// Alamat tujuan.
    jalur: &'static str,
    /// Data jalur ikon.
    ikon: &'static str,
    /// Keterangan singkat.
    ket: &'static str,
}

/// Daftar tujuan navigasi tetap.
const TUJUAN: &[Tujuan] = &[
    Tujuan {
        label: "Dasbor",
        jalur: "/",
        ikon: ikon::DASBOR,
        ket: "Ringkasan kondisi rantai",
    },
    Tujuan {
        label: "Blok",
        jalur: "/blok",
        ikon: ikon::BLOK,
        ket: "Daftar blok terbaru",
    },
    Tujuan {
        label: "Transaksi",
        jalur: "/transaksi",
        ikon: ikon::TRANSAKSI,
        ket: "Transaksi terkonfirmasi",
    },
    Tujuan {
        label: "Dompet",
        jalur: "/dompet",
        ikon: ikon::DOMPET,
        ket: "Dompet non-kustodian di peramban",
    },
    Tujuan {
        label: "Portal Pengembang",
        jalur: "/pengembang",
        ikon: ikon::PENGEMBANG,
        ket: "Endpoint, contoh kode, dan batas laju",
    },
    Tujuan {
        label: "Statistik Node",
        jalur: "/jaringan",
        ikon: ikon::JARINGAN,
        ket: "Statistik dan kesehatan node",
    },
    Tujuan {
        label: "Tentang",
        jalur: "/tentang",
        ikon: ikon::INFO,
        ket: "Maksud proyek dan batas kemampuannya",
    },
];

/// Menyaring tujuan tetap berdasarkan kueri.
fn saring(kueri: &str) -> Vec<&'static Tujuan> {
    let kueri = kueri.trim().to_lowercase();

    TUJUAN
        .iter()
        .filter(|tujuan| {
            kueri.is_empty()
                || tujuan.label.to_lowercase().contains(&kueri)
                || tujuan.ket.to_lowercase().contains(&kueri)
        })
        .collect()
}

/// Menelusuri kueri ke rantai lalu membuka halaman yang cocok.
fn telusuri<N>(
    kueri: String,
    navigasi: N,
    toko: Option<ToastStore>,
    buka: RwSignal<bool>,
    isi_kueri: RwSignal<String>,
) where
    N: Fn(&str, NavigateOptions) + 'static,
{
    if kueri.is_empty() {
        return;
    }

    spawn_local(async move {
        match api::cari(&kueri).await {
            Ok(hasil) => {
                let tujuan = match hasil {
                    HasilPencarian::Blok { blok } => format!("/blok/{}", blok.indeks),
                    HasilPencarian::Transaksi { transaksi } => {
                        format!("/transaksi/{}", transaksi.transaksi.hash)
                    }
                    HasilPencarian::Akun { alamat } => format!("/akun/{alamat}"),
                    HasilPencarian::TidakDitemukan { kueri } => {
                        if let Some(toko) = toko {
                            toko.galat(format!(
                                "Tidak ada blok, transaksi, atau akun yang cocok dengan \"{kueri}\"."
                            ));
                        }
                        return;
                    }
                };

                buka.set(false);
                isi_kueri.set(String::new());
                navigasi(&tujuan, NavigateOptions::default());
            }
            Err(galat) => {
                if let Some(toko) = toko {
                    toko.galat(galat.pesan());
                }
            }
        }
    });
}

/// Palet perintah yang dapat dibuka dan ditutup.
#[component]
pub fn Palet(
    /// Status buka palet.
    buka: RwSignal<bool>,
) -> impl IntoView {
    view! {
        <Show when=move || buka.get()>
            <IsiPalet buka=buka />
        </Show>
    }
}

/// Isi palet: kotak masukan, daftar hasil, dan petunjuk papan tuts.
#[component]
fn IsiPalet(
    /// Status buka palet.
    buka: RwSignal<bool>,
) -> impl IntoView {
    let navigasi = use_navigate();
    let kueri = RwSignal::new(String::new());
    let sorot = RwSignal::new(0usize);
    let toko = toast::pakai_toast_opsional();

    let tutup = move || {
        buka.set(false);
        kueri.set(String::new());
        sorot.set(0);
    };

    let pilih = {
        let navigasi = navigasi.clone();
        move |jalur: String| {
            navigasi(&jalur, NavigateOptions::default());
            buka.set(false);
            kueri.set(String::new());
            sorot.set(0);
        }
    };

    // Fokuskan masukan setelah dialog benar-benar terpasang di DOM.
    Effect::new(move |_| {
        gloo_timers::callback::Timeout::new(20, || dom::fokus_elemen(ID_MASUKAN)).forget();
    });

    let pilih_tuts = pilih.clone();
    let navigasi_tuts = navigasi.clone();

    let saat_tuts = move |ev: web_sys::KeyboardEvent| {
        let cocok = saring(&kueri.get_untracked());

        match ev.key().as_str() {
            "Escape" => {
                ev.prevent_default();
                tutup();
            }
            "ArrowDown" => {
                ev.prevent_default();
                if !cocok.is_empty() {
                    sorot.update(|indeks| *indeks = (*indeks + 1) % cocok.len());
                }
            }
            "ArrowUp" => {
                ev.prevent_default();
                if !cocok.is_empty() {
                    sorot.update(|indeks| {
                        *indeks = if *indeks == 0 {
                            cocok.len() - 1
                        } else {
                            *indeks - 1
                        };
                    });
                }
            }
            "Enter" => {
                ev.prevent_default();
                let teks = kueri.get_untracked();
                if teks.trim().is_empty() {
                    if let Some(tujuan) = cocok.get(sorot.get_untracked()) {
                        pilih_tuts(tujuan.jalur.to_string());
                    }
                } else {
                    telusuri(
                        teks.trim().to_string(),
                        navigasi_tuts.clone(),
                        toko,
                        buka,
                        kueri,
                    );
                }
            }
            _ => {}
        }
    };

    view! {
        <div class="latar-modal" on:click=move |_| tutup()>
            <div
                class="palet"
                role="dialog"
                aria-modal="true"
                aria-label="Pencarian dan navigasi"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="palet-masukan">
                    <Ikon jalur=ikon::CARI ukuran=16 />
                    <input
                        id=ID_MASUKAN
                        type="text"
                        autocomplete="off"
                        spellcheck="false"
                        placeholder="Cari blok, transaksi, alamat, atau halaman…"
                        prop:value=move || kueri.get()
                        on:input=move |ev| {
                            kueri.set(event_target_value(&ev));
                            sorot.set(0);
                        }
                        on:keydown=saat_tuts
                    />
                    <kbd>"esc"</kbd>
                </div>

                <div class="palet-hasil">
                    {move || {
                        let teks = kueri.get();
                        if teks.trim().is_empty() {
                            return ().into_any();
                        }

                        let navigasi = navigasi.clone();
                        let kata = teks.trim().to_string();
                        let kata_tombol = kata.clone();

                        view! {
                            <button
                                type="button"
                                class="palet-item sorot"
                                on:click=move |_| {
                                    telusuri(
                                        kata_tombol.clone(),
                                        navigasi.clone(),
                                        toko,
                                        buka,
                                        kueri,
                                    );
                                }
                            >
                                <span class="palet-ikon">
                                    <Ikon jalur=ikon::CARI ukuran=15 />
                                </span>
                                <span class="palet-teks">
                                    <span class="palet-judul">"Telusuri rantai: " {kata}</span>
                                    <span class="palet-ket">
                                        "Blok menurut tinggi, transaksi menurut hash, atau alamat akun"
                                    </span>
                                </span>
                            </button>
                        }
                            .into_any()
                    }}

                    {move || {
                        let teks = kueri.get();
                        let kosong = teks.trim().is_empty();
                        let cocok = saring(&teks);
                        let aktif = sorot.get();

                        cocok
                            .into_iter()
                            .enumerate()
                            .map(|(indeks, tujuan)| {
                                let kelas = if kosong && indeks == aktif {
                                    "palet-item sorot"
                                } else {
                                    "palet-item"
                                };
                                let jalur = tujuan.jalur.to_string();
                                let pilih = pilih.clone();
                                view! {
                                    <button
                                        type="button"
                                        class=kelas
                                        on:click=move |_| pilih(jalur.clone())
                                    >
                                        <span class="palet-ikon">
                                            <Ikon jalur=tujuan.ikon ukuran=15 />
                                        </span>
                                        <span class="palet-teks">
                                            <span class="palet-judul">{tujuan.label}</span>
                                            <span class="palet-ket">{tujuan.ket}</span>
                                        </span>
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <div class="palet-kaki">
                    <span><kbd>"↑"</kbd> <kbd>"↓"</kbd> " pilih"</span>
                    <span><kbd>"enter"</kbd> " buka"</span>
                    <span><kbd>"esc"</kbd> " tutup"</span>
                </div>
            </div>
        </div>
    }
}
