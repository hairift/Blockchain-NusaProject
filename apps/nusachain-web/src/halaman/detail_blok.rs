//! Halaman detail satu blok, termasuk bukti inklusi Merkle.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Alamat, Hash, Kartu, KepalaKartu, KotakGalat, Lencana, Rangka, Rincian, RincianItem, Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::realtime::Realtime;

/// Halaman detail blok.
#[component]
pub fn HalamanDetailBlok() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let params = use_params_map();
    let posisi_bukti = RwSignal::new(None::<usize>);

    let tinggi = Memo::new(move |_| {
        params.with(|peta| peta.get("tinggi").and_then(|teks| teks.parse::<u64>().ok()))
    });

    let blok = LocalResource::new(move || {
        let _ = realtime.versi.get();
        let tinggi = tinggi.get();
        async move {
            match tinggi {
                Some(tinggi) => api::blok(tinggi).await,
                None => Err(crate::api::GalatJaringan::Api {
                    kode: "PARAMETER_TIDAK_VALID".to_string(),
                    pesan: "Nomor blok pada alamat halaman bukan angka yang sah.".to_string(),
                }),
            }
        }
    });

    let bukti = LocalResource::new(move || {
        let tinggi = tinggi.get();
        let posisi = posisi_bukti.get();
        async move {
            match (tinggi, posisi) {
                (Some(tinggi), Some(posisi)) => Some(api::bukti_merkle(tinggi, posisi).await),
                _ => None,
            }
        }
    });

    view! {
        <div class="kepala-halaman">
            <div class="judul">
                <h1>
                    {move || match tinggi.get() {
                        Some(tinggi) => format!("Blok #{}", format::angka(tinggi)),
                        None => "Blok tidak dikenal".to_string(),
                    }}
                </h1>
                <p class="keterangan">
                    "Header blok, daftar transaksi, dan bukti inklusi Merkle untuk setiap transaksi."
                </p>
            </div>
            <div class="kepala-aksi">
                <Tautan jalur="/blok" kelas="tombol tombol-hantu tombol-kecil">
                    <Ikon jalur=ikon::PANAH_KIRI ukuran=14 />
                    <span>"Semua blok"</span>
                </Tautan>
            </div>
        </div>

        {move || match blok.get() {
            None => view! { <Rangka baris=8 /> }.into_any(),
            Some(Err(galat)) => view! { <KotakGalat galat=galat /> }.into_any(),
            Some(Ok(data)) => {
                let jumlah_transaksi = data.daftar_transaksi.len();
                let baris = data
                    .daftar_transaksi
                    .clone()
                    .into_iter()
                    .enumerate()
                    .map(|(indeks, transaksi)| {
                        let jalur = format!("/transaksi/{}", transaksi.hash);
                        let hash_teks = format::hash_pendek(&transaksi.hash);
                        let jenis = transaksi.label_jenis().to_string();
                        let pengirim = transaksi.pengirim.clone();
                        let penerima = transaksi.penerima.clone();
                        let nilai = format::nusa(transaksi.jumlah);
                        let ongkos = format::nusa(transaksi.biaya_transaksi);

                        view! {
                            <tr>
                                <td class="kolom-utama">{indeks}</td>
                                <td>
                                    <Tautan jalur=jalur kelas="tabel-tautan">
                                        <span class="hash-pendek">{hash_teks}</span>
                                    </Tautan>
                                </td>
                                <td><Lencana jenis="netral">{jenis}</Lencana></td>
                                <td>
                                    {if pengirim.is_empty() {
                                        view! { <span class="redup">"penerbitan"</span> }.into_any()
                                    } else {
                                        view! { <Alamat alamat=pengirim /> }.into_any()
                                    }}
                                </td>
                                <td><Alamat alamat=penerima /></td>
                                <td class="kanan">{nilai}</td>
                                <td class="kanan">{ongkos}</td>
                                <td class="kanan">
                                    <button
                                        type="button"
                                        class=move || if posisi_bukti.get() == Some(indeks) {
                                            "tombol tombol-hantu tombol-kecil aktif"
                                        } else {
                                            "tombol tombol-hantu tombol-kecil"
                                        }
                                        title="Tampilkan bukti inklusi Merkle"
                                        on:click=move |_| posisi_bukti.set(Some(indeks))
                                    >
                                        <Ikon jalur=ikon::LAPISAN ukuran=13 />
                                        <span>"Bukti"</span>
                                    </button>
                                </td>
                            </tr>
                        }
                    })
                    .collect_view();

                let penambang = data.penambang().map(|alamat| alamat.to_string());
                let indeks = data.indeks;
                let lencana_indeks = format!("#{}", format::angka(indeks));
                let hash_blok = data.hash.clone();
                let hash_sebelumnya = data.hash_sebelumnya.clone();
                let akar_merkle = data.akar_transaksi.clone();
                let waktu_blok = format::waktu(data.waktu_dibuat);
                let kesulitan = format!("{} nol heksadesimal", data.tingkat_kesulitan);
                let nonce = data.nonce.to_string();
                let jumlah_tx_teks = jumlah_transaksi.to_string();
                let total_nilai = format::nusa(data.total_nilai());
                let total_biaya = format::nusa(data.total_biaya());
                let jumlah_transaksi_teks = format!("{} transaksi", jumlah_transaksi);

                view! {
                    <div class="grid-samping">
                        <Kartu>
                            <KepalaKartu judul="Header blok" ikon=ikon::BLOK>
                                <Lencana jenis="aksen">{lencana_indeks}</Lencana>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                <Rincian>
                                    <RincianItem label="Hash blok" mono=true penuh=true>
                                        <Hash nilai=hash_blok />
                                    </RincianItem>
                                    <RincianItem label="Hash sebelumnya" mono=true penuh=true>
                                        {if indeks == 0 {
                                            view! { <span class="redup">"blok genesis"</span> }.into_any()
                                        } else {
                                            view! { <Hash nilai=hash_sebelumnya /> }.into_any()
                                        }}
                                    </RincianItem>
                                    <RincianItem label="Akar Merkle" mono=true penuh=true>
                                        <Hash nilai=akar_merkle />
                                    </RincianItem>
                                    <RincianItem label="Waktu">{waktu_blok}</RincianItem>
                                    <RincianItem label="Kesulitan">{kesulitan}</RincianItem>
                                    <RincianItem label="Nonce" mono=true>{nonce}</RincianItem>
                                    <RincianItem label="Jumlah transaksi">{jumlah_tx_teks}</RincianItem>
                                    <RincianItem label="Total nilai transfer">{total_nilai}</RincianItem>
                                    <RincianItem label="Total biaya">{total_biaya}</RincianItem>
                                    <RincianItem label="Penambang">
                                        {match penambang {
                                            Some(alamat) => view! { <Alamat alamat=alamat /> }.into_any(),
                                            None => view! { <span class="redup">"tidak tercatat"</span> }.into_any(),
                                        }}
                                    </RincianItem>
                                </Rincian>
                            </div>
                        </Kartu>

                        <Kartu>
                            <KepalaKartu judul="Bukti inklusi Merkle" ikon=ikon::LAPISAN>
                                <span class="redup">"pilih transaksi"</span>
                            </KepalaKartu>
                            <div class="kartu-isi">
                                {move || match bukti.get() {
                                    None => view! {
                                        <p class="redup">
                                            "Klik tombol Bukti pada salah satu transaksi untuk melihat jalur hash dari transaksi tersebut menuju akar Merkle blok ini."
                                        </p>
                                    }
                                        .into_any(),
                                    Some(None) => view! {
                                        <p class="redup">"Belum ada transaksi yang dipilih."</p>
                                    }
                                        .into_any(),
                                    Some(Some(Err(galat))) => {
                                        view! { <KotakGalat galat=galat /> }.into_any()
                                    }
                                    Some(Some(Ok(data_bukti))) => {
                                        let langkah = data_bukti
                                            .jalur
                                            .iter()
                                            .enumerate()
                                            .map(|(indeks, langkah)| {
                                                view! {
                                                    <div class="endpoint">
                                                        <span class="metode get">{indeks + 1}</span>
                                                        <div class="endpoint-ket">
                                                            {if langkah.pendamping_kiri {
                                                                "pendamping di kiri"
                                                            } else {
                                                                "pendamping di kanan"
                                                            }}
                                                        </div>
                                                        <span class="endpoint-jalur">
                                                            {format::hash_pendek(&langkah.hash_pendamping)}
                                                        </span>
                                                    </div>
                                                }
                                            })
                                            .collect_view();

                                        view! {
                                            <div class="tumpuk">
                                                <Rincian>
                                                    <RincianItem label="Posisi">
                                                        {format!("{} dari {}", data_bukti.indeks, data_bukti.total_daun)}
                                                    </RincianItem>
                                                    <RincianItem label="Panjang jalur">
                                                        {format!("{} langkah", data_bukti.jalur.len())}
                                                    </RincianItem>
                                                    <RincianItem label="Hash transaksi" mono=true penuh=true>
                                                        <Hash nilai=data_bukti.hash_transaksi.clone() />
                                                    </RincianItem>
                                                </Rincian>
                                                <div>{langkah}</div>
                                            </div>
                                        }
                                            .into_any()
                                    }
                                }}
                            </div>
                        </Kartu>
                    </div>

                    <div style="margin-top: 16px">
                        <Kartu>
                            <KepalaKartu judul="Transaksi pada blok ini" ikon=ikon::TRANSAKSI>
                                <span class="redup">{jumlah_transaksi_teks}</span>
                            </KepalaKartu>
                            <div class="tabel-wadah">
                                <table class="tabel">
                                    <thead>
                                        <tr>
                                            <th>"#"</th>
                                            <th>"Hash"</th>
                                            <th>"Jenis"</th>
                                            <th>"Pengirim"</th>
                                            <th>"Penerima"</th>
                                            <th class="kanan">"Nilai"</th>
                                            <th class="kanan">"Biaya"</th>
                                            <th class="kanan">"Bukti"</th>
                                        </tr>
                                    </thead>
                                    <tbody>{baris}</tbody>
                                </table>
                            </div>
                        </Kartu>
                    </div>
                }
                    .into_any()
            }
        }}
    }
}
