//! Halaman dasbor: ringkasan kondisi rantai dengan data sungguhan.

use leptos::prelude::*;
use leptos::task::spawn_local;

use nusachain_core::konstanta::UNIT_PER_NUSA;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Hash, Kartu, KepalaHalaman, KepalaKartu, Kosong, KotakGalat, Lencana, Rangka, Rincian,
    RincianItem, Stat, Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::toast;
use crate::model::{AktivitasJam, CatatanTransaksi, RingkasBlok};
use crate::realtime::Realtime;

/// Tinggi kanvas grafik aktivitas.
const TINGGI_GRAFIK: f64 = 190.0;
/// Lebar kanvas grafik aktivitas.
const LEBAR_GRAFIK: f64 = 760.0;
/// Ruang kosong di kiri kanvas untuk label sumbu.
const PADDING_KIRI: f64 = 34.0;
/// Ruang kosong di bawah kanvas untuk label jam.
const PADDING_BAWAH: f64 = 22.0;
/// Jumlah garis kisi horizontal.
const GARIS_KISI: usize = 4;

/// Grafik aktivitas per jam berupa batang jumlah blok dan garis jumlah transaksi.
#[component]
fn GrafikAktivitas(
    /// Deret data aktivitas, terurut dari jam terlama.
    data: Vec<AktivitasJam>,
) -> impl IntoView {
    if data.is_empty() {
        return view! {
            <Kosong
                judul="Belum ada aktivitas"
                teks="Grafik akan terisi setelah node menambang blok pertama."
            />
        }
        .into_any();
    }

    let puncak = data
        .iter()
        .map(|titik| titik.transaksi.max(titik.blok))
        .max()
        .unwrap_or(1)
        .max(1) as f64;

    let lebar_plot = LEBAR_GRAFIK - PADDING_KIRI;
    let tinggi_plot = TINGGI_GRAFIK - PADDING_BAWAH;
    let jumlah = data.len() as f64;
    let lebar_slot = lebar_plot / jumlah;
    let lebar_batang = (lebar_slot * 0.55).max(2.0);

    let koordinat_x = |indeks: usize| PADDING_KIRI + lebar_slot * (indeks as f64 + 0.5);
    let koordinat_y = |nilai: f64| tinggi_plot - (nilai / puncak) * (tinggi_plot - 12.0);

    let batang = data
        .iter()
        .enumerate()
        .map(|(indeks, titik)| {
            let x = koordinat_x(indeks) - lebar_batang / 2.0;
            let y = koordinat_y(titik.blok as f64);
            let tinggi = (tinggi_plot - y).max(0.0);
            view! {
                <rect
                    class="grafik-batang"
                    x=format!("{x:.2}")
                    y=format!("{y:.2}")
                    width=format!("{lebar_batang:.2}")
                    height=format!("{tinggi:.2}")
                    rx="1.5"
                >
                    <title>{format!("{}: {} blok, {} transaksi", titik.label, titik.blok, titik.transaksi)}</title>
                </rect>
            }
        })
        .collect_view();

    let titik_garis: Vec<String> = data
        .iter()
        .enumerate()
        .map(|(indeks, titik)| {
            format!(
                "{:.2},{:.2}",
                koordinat_x(indeks),
                koordinat_y(titik.transaksi as f64)
            )
        })
        .collect();

    let garis = titik_garis.join(" ");
    let area = format!(
        "{:.2},{:.2} {} {:.2},{:.2}",
        PADDING_KIRI,
        tinggi_plot,
        garis,
        koordinat_x(data.len() - 1),
        tinggi_plot
    );

    let kisi = (0..=GARIS_KISI)
        .map(|langkah| {
            let y = tinggi_plot - (langkah as f64 / GARIS_KISI as f64) * (tinggi_plot - 12.0);
            let nilai = (puncak * langkah as f64 / GARIS_KISI as f64).round() as u64;
            view! {
                <line class="grafik-kisi" x1=PADDING_KIRI.to_string() y1=format!("{y:.2}") x2=LEBAR_GRAFIK.to_string() y2=format!("{y:.2}")></line>
                <text class="grafik-sumbu" x=format!("{:.0}", PADDING_KIRI - 8.0) y=format!("{:.2}", y + 3.0) text-anchor="end">
                    {nilai.to_string()}
                </text>
            }
        })
        .collect_view();

    let label_jam = data
        .iter()
        .enumerate()
        .filter(|(indeks, _)| indeks % 4 == 0)
        .map(|(indeks, titik)| {
            view! {
                <text
                    class="grafik-sumbu"
                    x=format!("{:.2}", koordinat_x(indeks))
                    y=format!("{:.2}", tinggi_plot + 14.0)
                    text-anchor="middle"
                >
                    {format::jam_singkat(titik.waktu)}
                </text>
            }
        })
        .collect_view();

    view! {
        <div class="grafik">
            <svg viewBox=format!("0 0 {LEBAR_GRAFIK} {TINGGI_GRAFIK}") role="img" aria-label="Aktivitas transaksi dan blok per jam">
                <defs>
                    <linearGradient id="gradien-aktivitas" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0%" stop-color="var(--aksen)" stop-opacity="0.18"></stop>
                        <stop offset="100%" stop-color="var(--aksen)" stop-opacity="0"></stop>
                    </linearGradient>
                </defs>
                {kisi}
                {batang}
                <polygon class="grafik-area" points=area></polygon>
                <polyline class="grafik-garis" points=garis></polyline>
                {label_jam}
            </svg>
        </div>
    }
    .into_any()
}

/// Baris tabel ringkas untuk satu blok.
fn baris_blok(blok: RingkasBlok) -> impl IntoView {
    let jalur = format!("/blok/{}", blok.indeks);
    let penambang = blok.penambang.clone().unwrap_or_else(|| "—".to_string());

    view! {
        <tr>
            <td class="kolom-utama">
                <Tautan jalur=jalur kelas="tabel-tautan">
                    {format::angka(blok.indeks)}
                </Tautan>
            </td>
            <td><Hash nilai=blok.hash.clone() pendek=true /></td>
            <td class="kanan">{blok.jumlah_transaksi}</td>
            <td>{format::relatif(blok.waktu_dibuat)}</td>
            <td>
                {if penambang == "—" {
                    view! { <span class="redup">"—"</span> }.into_any()
                } else {
                    view! { <span class="hash-pendek">{format::alamat_pendek(&penambang)}</span> }
                        .into_any()
                }}
            </td>
        </tr>
    }
}

/// Baris tabel ringkas untuk satu transaksi.
fn baris_transaksi(catatan: CatatanTransaksi) -> impl IntoView {
    let jalur = format!("/transaksi/{}", catatan.transaksi.hash);
    let jenis = catatan.transaksi.label_jenis().to_string();
    let kelas_jenis = if catatan.transaksi.adalah_penerbitan() {
        "aksen"
    } else {
        "netral"
    };

    view! {
        <tr>
            <td><Hash nilai=catatan.transaksi.hash.clone() pendek=true /></td>
            <td><Lencana jenis=kelas_jenis>{jenis}</Lencana></td>
            <td class="kanan">{format::nusa(catatan.transaksi.jumlah)}</td>
            <td>
                <Tautan jalur=jalur kelas="tabel-tautan">
                    {format!("#{}", format::angka(catatan.blok))}
                </Tautan>
            </td>
        </tr>
    }
}

/// Halaman dasbor.
#[component]
pub fn HalamanDasbor() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let toko = toast::pakai_toast();
    let sedang_menambang = RwSignal::new(false);

    let sumber = LocalResource::new(move || {
        let _ = realtime.versi.get();
        async move {
            let ringkasan = api::ringkasan().await;
            let aktivitas = api::aktivitas(24).await;
            let blok = api::daftar_blok(1, 8).await;
            let transaksi = api::daftar_transaksi(1, 8).await;
            (ringkasan, aktivitas, blok, transaksi)
        }
    });

    let tambang_sekarang = move |_| {
        if sedang_menambang.get_untracked() {
            return;
        }
        sedang_menambang.set(true);

        spawn_local(async move {
            match api::tambang(None).await {
                Ok(blok) => toko.sukses(format!(
                    "Blok #{} berhasil ditambang dengan {} transaksi.",
                    format::angka(blok.indeks),
                    blok.daftar_transaksi.len()
                )),
                Err(galat) => toko.galat(galat.pesan()),
            }
            sedang_menambang.set(false);
            sumber.refetch();
        });
    };

    view! {
        <KepalaHalaman
            judul="Dasbor"
            keterangan="Kondisi rantai NusaChain saat ini. Semua angka diambil langsung dari node, tanpa data contoh."
        >
            <Tautan jalur="/jaringan" kelas="tombol tombol-hantu tombol-kecil">
                <Ikon jalur=ikon::JARINGAN ukuran=14 />
                <span>"Statistik node"</span>
            </Tautan>
            <button
                type="button"
                class="tombol tombol-utama tombol-kecil"
                disabled=move || sedang_menambang.get()
                on:click=tambang_sekarang
            >
                <Ikon jalur=ikon::TAMBANG ukuran=14 />
                <span>{move || if sedang_menambang.get() { "Menambang…" } else { "Tambah blok" }}</span>
            </button>
        </KepalaHalaman>

        {move || match sumber.get() {
            None => view! { <Rangka baris=8 /> }.into_any(),
            Some((Err(galat), _, _, _)) => view! { <KotakGalat galat=galat /> }.into_any(),
            Some((Ok(ringkasan), aktivitas, blok, transaksi)) => {
                view! {
                    <div class="petak-stat">
                        <Stat
                            label="Ketinggian"
                            nilai=format::angka(ringkasan.tinggi)
                            satuan="blok"
                            ikon=ikon::BLOK
                            catatan=format!("Pucuk {}", format::hash_pendek(&ringkasan.hash_pucuk))
                        />
                        <Stat
                            label="Total suplai"
                            nilai=format::angka(ringkasan.total_suplai / UNIT_PER_NUSA)
                            satuan="NUSA"
                            ikon=ikon::LAPISAN
                            catatan=format!(
                                "Hadiah blok berikutnya {} NUSA",
                                format::angka(ringkasan.hadiah_blok / UNIT_PER_NUSA),
                            )
                        />
                        <Stat
                            label="Transaksi"
                            nilai=format::angka(ringkasan.jumlah_transaksi)
                            satuan="terkonfirmasi"
                            ikon=ikon::TRANSAKSI
                            catatan=format!("{} menunggu di mempool", ringkasan.transaksi_tertunda)
                        />
                        <Stat
                            label="Kesulitan"
                            nilai=ringkasan.kesulitan.to_string()
                            satuan="nol heksadesimal"
                            ikon=ikon::TAMBANG
                            catatan=format!(
                                "Berikutnya {} · rata-rata {}",
                                ringkasan.kesulitan_berikutnya,
                                ringkasan
                                    .waktu_blok_rata_rata
                                    .map(|detik| format::durasi(detik.max(0.0).round() as i64))
                                    .unwrap_or_else(|| "—".to_string()),
                            )
                        />
                    </div>

                    <div class="grid-samping">
                        <Kartu>
                            <KepalaKartu judul="Aktivitas 24 jam" ikon=ikon::NAIK>
                                <div class="grafik-legend">
                                    <span><i></i>"transaksi"</span>
                                    <span><i style="opacity:.35"></i>"blok"</span>
                                </div>
                            </KepalaKartu>
                            <div class="kartu-isi">
                                {match aktivitas {
                                    Ok(data) => view! { <GrafikAktivitas data=data /> }.into_any(),
                                    Err(galat) => {
                                        view! {
                                            <div class="pemberitahuan peringatan">
                                                <Ikon jalur=ikon::PERINGATAN ukuran=16 />
                                                <div>{galat.pesan()}</div>
                                            </div>
                                        }
                                            .into_any()
                                    }
                                }}
                            </div>
                        </Kartu>

                        <Kartu>
                            <KepalaKartu judul="Status jaringan" ikon=ikon::JARINGAN>
                                <Lencana jenis="sukses">"aktif"</Lencana>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                <Rincian>
                                    <RincianItem label="Jaringan">{ringkasan.id_jaringan.clone()}</RincianItem>
                                    <RincianItem label="Versi node" mono=true>{ringkasan.versi.clone()}</RincianItem>
                                    <RincianItem label="Uptime">
                                        {format::durasi(ringkasan.uptime_detik)}
                                    </RincianItem>
                                    <RincianItem label="Akun aktif">
                                        {format::angka(ringkasan.jumlah_akun as u64)}
                                    </RincianItem>
                                    <RincianItem label="Kerja kumulatif" mono=true>
                                        {format::hash_pendek(&ringkasan.kerja_kumulatif)}
                                    </RincianItem>
                                    <RincianItem label="Basis data">
                                        {format::ukuran_byte(ringkasan.ukuran_penyimpanan)}
                                    </RincianItem>
                                    <RincianItem label="Penambang otomatis">
                                        <Lencana jenis=if ringkasan.penambangan_otomatis { "sukses" } else { "netral" }>
                                            {if ringkasan.penambangan_otomatis { "aktif" } else { "nonaktif" }}
                                        </Lencana>
                                    </RincianItem>
                                    <RincianItem label="Blok pucuk">
                                        {format::relatif(ringkasan.waktu_blok_terakhir)}
                                    </RincianItem>
                                </Rincian>
                            </div>
                        </Kartu>
                    </div>

                    <div class="grid-2" style="margin-top: 16px">
                        <Kartu>
                            <KepalaKartu judul="Blok terbaru" ikon=ikon::BLOK>
                                <Tautan jalur="/blok" kelas="kartu-tautan">
                                    <span>"Semua blok"</span>
                                    <Ikon jalur=ikon::PANAH_KANAN ukuran=12 />
                                </Tautan>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                {match blok {
                                    Ok((daftar, _)) if daftar.is_empty() => {
                                        view! {
                                            <Kosong
                                                judul="Belum ada blok"
                                                teks="Tambang blok pertama untuk memulai rantai."
                                            />
                                        }
                                            .into_any()
                                    }
                                    Ok((daftar, _)) => {
                                        view! {
                                            <div class="tabel-wadah">
                                                <table class="tabel">
                                                    <thead>
                                                        <tr>
                                                            <th>"Tinggi"</th>
                                                            <th>"Hash"</th>
                                                            <th class="kanan">"Tx"</th>
                                                            <th>"Penambang"</th>
                                                            <th>"Waktu"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {daftar.into_iter().map(baris_blok).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                            .into_any()
                                    }
                                    Err(galat) => {
                                        view! { <KotakGalat galat=galat /> }.into_any()
                                    }
                                }}
                            </div>
                        </Kartu>

                        <Kartu>
                            <KepalaKartu judul="Transaksi terbaru" ikon=ikon::TRANSAKSI>
                                <Tautan jalur="/transaksi" kelas="kartu-tautan">
                                    <span>"Semua transaksi"</span>
                                    <Ikon jalur=ikon::PANAH_KANAN ukuran=12 />
                                </Tautan>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                {match transaksi {
                                    Ok((daftar, _)) if daftar.is_empty() => {
                                        view! {
                                            <Kosong
                                                judul="Belum ada transaksi"
                                                teks="Transaksi akan muncul setelah ada transfer atau blok baru."
                                                aksi_label="Buka dompet"
                                                aksi_tautan="/dompet"
                                            />
                                        }
                                            .into_any()
                                    }
                                    Ok((daftar, _)) => {
                                        view! {
                                            <div class="tabel-wadah">
                                                <table class="tabel">
                                                    <thead>
                                                        <tr>
                                                            <th>"Hash"</th>
                                                            <th>"Jenis"</th>
                                                            <th class="kanan">"Nilai"</th>
                                                            <th class="kanan">"Blok"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {daftar.into_iter().map(baris_transaksi).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                            .into_any()
                                    }
                                    Err(galat) => {
                                        view! { <KotakGalat galat=galat /> }.into_any()
                                    }
                                }}
                            </div>
                        </Kartu>
                    </div>
                }
                    .into_any()
            }
        }}
    }
}
