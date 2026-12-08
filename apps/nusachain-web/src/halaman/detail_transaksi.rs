//! Halaman detail satu transaksi.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Alamat, Hash, Kartu, KepalaKartu, KotakGalat, Lencana, Rangka, Rincian, RincianItem, Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::realtime::Realtime;

/// Halaman detail transaksi.
#[component]
pub fn HalamanDetailTransaksi() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let params = use_params_map();

    let hash = Memo::new(move |_| params.with(|peta| peta.get("hash")));

    let sumber = LocalResource::new(move || {
        let _ = realtime.versi.get();
        let hash = hash.get();
        async move {
            match hash {
                Some(hash) => api::transaksi(&hash).await,
                None => Err(crate::api::GalatJaringan::Api {
                    kode: "PARAMETER_TIDAK_VALID".to_string(),
                    pesan: "Hash transaksi pada alamat halaman tidak terbaca.".to_string(),
                }),
            }
        }
    });

    view! {
        <div class="kepala-halaman">
            <div class="judul">
                <h1>"Detail transaksi"</h1>
                <p class="keterangan">
                    {move || match hash.get() {
                        Some(hash) => format::hash_pendek(&hash),
                        None => "Hash tidak dikenal".to_string(),
                    }}
                </p>
            </div>
            <div class="kepala-aksi">
                <Tautan jalur="/transaksi" kelas="tombol tombol-hantu tombol-kecil">
                    <Ikon jalur=ikon::PANAH_KIRI ukuran=14 />
                    <span>"Semua transaksi"</span>
                </Tautan>
            </div>
        </div>

        {move || match sumber.get() {
            None => view! { <Rangka baris=7 /> }.into_any(),
            Some(Err(galat)) => view! { <KotakGalat galat=galat /> }.into_any(),
            Some(Ok(catatan)) => {
                let transaksi = catatan.transaksi.clone();
                let jalur_blok = format!("/blok/{}", catatan.blok);
                let penerbitan = transaksi.adalah_penerbitan();

                let lencana_jenis = if penerbitan { "aksen" } else { "netral" };
                let jenis = transaksi.label_jenis().to_string();
                let jenis_rincian = jenis.clone();
                let hash_teks = transaksi.hash.clone();
                let nilai = format::nusa(transaksi.jumlah);
                let ongkos = format::nusa(transaksi.biaya_transaksi);
                let nonce = transaksi.nonce.to_string();
                let pengirim = transaksi.pengirim.clone();
                let penerima = transaksi.penerima.clone();
                let tanda_tangan = transaksi.tanda_tangan.clone();
                let lencana_blok = format!("#{}", format::angka(catatan.blok));
                let posisi = catatan.posisi.to_string();
                let waktu_blok = format!(
                    "{} · {}",
                    format::tanggal(catatan.waktu),
                    format::jam_presisi(catatan.waktu)
                );
                let umur = format::relatif(catatan.waktu);

                view! {
                    <div class="grid-samping">
                        <Kartu>
                            <KepalaKartu judul="Ringkasan transaksi" ikon=ikon::TRANSAKSI>
                                <Lencana jenis=lencana_jenis>{jenis}</Lencana>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                <Rincian>
                                    <RincianItem label="Hash transaksi" mono=true penuh=true>
                                        <Hash nilai=hash_teks />
                                    </RincianItem>
                                    <RincianItem label="Nilai">{nilai}</RincianItem>
                                    <RincianItem label="Biaya transaksi">{ongkos}</RincianItem>
                                    <RincianItem label="Nonce" mono=true>{nonce}</RincianItem>
                                    <RincianItem label="Jenis">{jenis_rincian}</RincianItem>
                                    <RincianItem label="Pengirim">
                                        {if pengirim.is_empty() {
                                            view! { <span class="redup">"penerbitan tanpa pengirim"</span> }
                                                .into_any()
                                        } else {
                                            view! { <Alamat alamat=pengirim /> }.into_any()
                                        }}
                                    </RincianItem>
                                    <RincianItem label="Penerima">
                                        <Alamat alamat=penerima />
                                    </RincianItem>
                                    <RincianItem label="Tanda tangan" mono=true penuh=true>
                                        {match tanda_tangan {
                                            Some(tanda) => view! { <Hash nilai=tanda /> }.into_any(),
                                            None => view! {
                                                <span class="redup">
                                                    "tidak perlu — transaksi penerbitan tidak ditandatangani"
                                                </span>
                                            }
                                                .into_any(),
                                        }}
                                    </RincianItem>
                                </Rincian>
                            </div>
                        </Kartu>

                        <Kartu>
                            <KepalaKartu judul="Konfirmasi" ikon=ikon::PERIKSA>
                                <Lencana jenis="sukses">"final"</Lencana>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                <Rincian>
                                    <RincianItem label="Blok">
                                        <Tautan jalur=jalur_blok kelas="tabel-tautan">
                                            {lencana_blok}
                                        </Tautan>
                                    </RincianItem>
                                    <RincianItem label="Posisi dalam blok">{posisi}</RincianItem>
                                    <RincianItem label="Waktu blok">{waktu_blok}</RincianItem>
                                    <RincianItem label="Umur">{umur}</RincianItem>
                                </Rincian>
                            </div>
                        </Kartu>
                    </div>
                }
                    .into_any()
            }
        }}
    }
}
