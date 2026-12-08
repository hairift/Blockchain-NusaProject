//! Halaman daftar blok.

use leptos::prelude::*;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Alamat, Hash, Kartu, KepalaHalaman, KepalaKartu, Kosong, KotakGalat, Rangka, Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::tabel::Paginasi;
use crate::realtime::Realtime;

/// Jumlah blok per halaman pada daftar.
const PER_HALAMAN: usize = 20;

/// Halaman daftar blok.
#[component]
pub fn HalamanBlok() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let halaman = RwSignal::new(1usize);

    let sumber = LocalResource::new(move || {
        let _ = realtime.versi.get();
        let halaman = halaman.get();
        async move { api::daftar_blok(halaman, PER_HALAMAN).await }
    });

    view! {
        <KepalaHalaman
            judul="Blok"
            keterangan="Setiap blok memuat transaksi yang sudah final. Klik satu baris untuk melihat header lengkap dan bukti inklusi Merkle."
        >
            <button
                type="button"
                class="tombol tombol-hantu tombol-kecil"
                on:click=move |_| sumber.refetch()
            >
                <Ikon jalur=ikon::MUAT_ULANG ukuran=14 />
                <span>"Segarkan"</span>
            </button>
        </KepalaHalaman>

        <Kartu>
            <KepalaKartu judul="Rantai blok" ikon=ikon::BLOK>
                <span class="redup">
                    {move || {
                        match sumber.get() {
                            Some(Ok((_, Some(meta)))) => {
                                format!("{} blok", format::angka(meta.total as u64))
                            }
                            _ => "memuat…".to_string(),
                        }
                    }}
                </span>
            </KepalaKartu>

            {move || match sumber.get() {
                None => {
                    view! { <div class="kartu-isi"><Rangka baris=8 /></div> }.into_any()
                }
                Some(Err(galat)) => {
                    view! { <div class="kartu-isi"><KotakGalat galat=galat /></div> }.into_any()
                }
                Some(Ok((daftar, meta))) => {
                    if daftar.is_empty() {
                        return view! {
                            <div class="kartu-isi">
                                <Kosong
                                    judul="Rantai masih kosong"
                                    teks="Belum ada blok yang ditambang. Jalankan penambang atau tambang satu blok dari dasbor."
                                    aksi_label="Buka dasbor"
                                    aksi_tautan="/"
                                />
                            </div>
                        }
                            .into_any();
                    }

                    let baris = daftar
                        .into_iter()
                        .map(|blok| {
                            let jalur = format!("/blok/{}", blok.indeks);
                            view! {
                                <tr>
                                    <td class="kolom-utama">
                                        <Tautan jalur=jalur kelas="tabel-tautan">
                                            {format::angka(blok.indeks)}
                                        </Tautan>
                                    </td>
                                    <td><Hash nilai=blok.hash.clone() pendek=true /></td>
                                    <td class="kanan">{blok.jumlah_transaksi}</td>
                                    <td class="kanan">{format::nusa(blok.total_nilai)}</td>
                                    <td class="kanan">{format::ukuran_byte(blok.ukuran_byte as u64)}</td>
                                    <td class="kanan">{blok.tingkat_kesulitan}</td>
                                    <td>
                                        {match blok.penambang.clone() {
                                            Some(alamat) => view! { <Alamat alamat=alamat /> }.into_any(),
                                            None => view! { <span class="redup">"—"</span> }.into_any(),
                                        }}
                                    </td>
                                    <td>{format::relatif(blok.waktu_dibuat)}</td>
                                </tr>
                            }
                        })
                        .collect_view();

                    let paginasi = meta
                        .filter(|meta| meta.total_halaman > 1)
                        .map(|meta| view! { <Paginasi halaman=halaman meta=meta /> });

                    view! {
                        <div class="tabel-wadah">
                            <table class="tabel">
                                <thead>
                                    <tr>
                                        <th>"Tinggi"</th>
                                        <th>"Hash"</th>
                                        <th class="kanan">"Tx"</th>
                                        <th class="kanan">"Nilai"</th>
                                        <th class="kanan">"Ukuran"</th>
                                        <th class="kanan">"Kesulitan"</th>
                                        <th>"Penambang"</th>
                                        <th>"Waktu"</th>
                                    </tr>
                                </thead>
                                <tbody>{baris}</tbody>
                            </table>
                        </div>
                        {paginasi}
                    }
                        .into_any()
                }
            }}
        </Kartu>
    }
}
