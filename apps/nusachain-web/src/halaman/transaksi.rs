//! Halaman daftar transaksi terkonfirmasi.

use leptos::prelude::*;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Kartu, KepalaHalaman, KepalaKartu, Kosong, KotakGalat, Lencana, Rangka, Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::tabel::Paginasi;
use crate::realtime::Realtime;

/// Jumlah transaksi per halaman pada daftar.
const PER_HALAMAN: usize = 25;

/// Halaman daftar transaksi.
#[component]
pub fn HalamanTransaksi() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let halaman = RwSignal::new(1usize);

    let sumber = LocalResource::new(move || {
        let _ = realtime.versi.get();
        let halaman = halaman.get();
        async move { api::daftar_transaksi(halaman, PER_HALAMAN).await }
    });

    view! {
        <KepalaHalaman
            judul="Transaksi"
            keterangan="Transaksi yang sudah masuk blok bersifat final. Transaksi di mempool belum tercantum di sini sampai ditambang."
        >
            <Tautan jalur="/dompet" kelas="tombol tombol-utama tombol-kecil">
                <Ikon jalur=ikon::DOMPET ukuran=14 />
                <span>"Kirim transaksi"</span>
            </Tautan>
        </KepalaHalaman>

        <Kartu>
            <KepalaKartu judul="Transaksi terkonfirmasi" ikon=ikon::TRANSAKSI>
                <button
                    type="button"
                    class="tombol tombol-hantu tombol-kecil"
                    on:click=move |_| sumber.refetch()
                >
                    <Ikon jalur=ikon::MUAT_ULANG ukuran=13 />
                    <span>"Segarkan"</span>
                </button>
            </KepalaKartu>

            {move || match sumber.get() {
                None => view! { <div class="kartu-isi"><Rangka baris=9 /></div> }.into_any(),
                Some(Err(galat)) => {
                    view! { <div class="kartu-isi"><KotakGalat galat=galat /></div> }.into_any()
                }
                Some(Ok((daftar, meta))) => {
                    if daftar.is_empty() {
                        return view! {
                            <div class="kartu-isi">
                                <Kosong
                                    judul="Belum ada transaksi"
                                    teks="Kirim transfer pertama dari halaman dompet, atau klaim koin uji coba lewat faucet testnet."
                                    aksi_label="Buka dompet"
                                    aksi_tautan="/dompet"
                                />
                            </div>
                        }
                            .into_any();
                    }

                    let baris = daftar
                        .into_iter()
                        .map(|catatan| {
                            let jalur = format!("/transaksi/{}", catatan.transaksi.hash);
                            let jalur_blok = format!("/blok/{}", catatan.blok);
                            let hash_teks = format::hash_pendek(&catatan.transaksi.hash);
                            let jenis = catatan.transaksi.label_jenis().to_string();
                            let nilai = format::nusa(catatan.transaksi.jumlah);
                            let ongkos = format::nusa(catatan.transaksi.biaya_transaksi);
                            let tinggi_blok = format!("#{}", format::angka(catatan.blok));
                            let urutan = catatan.urutan;
                            let waktu = format::relatif(catatan.waktu);

                            view! {
                                <tr>
                                    <td class="kolom-utama">
                                        <Tautan jalur=jalur kelas="tabel-tautan">
                                            <span class="hash-pendek">{hash_teks}</span>
                                        </Tautan>
                                    </td>
                                    <td>
                                        <Lencana jenis="netral">{jenis}</Lencana>
                                    </td>
                                    <td class="kanan">{nilai}</td>
                                    <td class="kanan">{ongkos}</td>
                                    <td>
                                        <Tautan jalur=jalur_blok kelas="tabel-tautan">
                                            {tinggi_blok}
                                        </Tautan>
                                    </td>
                                    <td class="kanan">{urutan}</td>
                                    <td>{waktu}</td>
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
                                        <th>"Hash"</th>
                                        <th>"Jenis"</th>
                                        <th class="kanan">"Nilai"</th>
                                        <th class="kanan">"Biaya"</th>
                                        <th>"Blok"</th>
                                        <th class="kanan">"Urutan"</th>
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
