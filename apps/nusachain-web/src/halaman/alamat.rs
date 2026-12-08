//! Halaman detail akun: saldo, nonce, dan riwayat transaksi.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_params_map;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Alamat, Hash, Kartu, KepalaKartu, Kosong, KotakGalat, Lencana, Rangka, Rincian, RincianItem,
    Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::toast;
use crate::realtime::Realtime;

/// Halaman detail akun.
#[component]
pub fn HalamanAlamat() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let toko = toast::pakai_toast();
    let params = use_params_map();
    let memproses = RwSignal::new(false);

    let alamat = Memo::new(move |_| params.with(|peta| peta.get("alamat")));

    let sumber = LocalResource::new(move || {
        let _ = realtime.versi.get();
        let alamat = alamat.get();
        async move {
            match alamat {
                Some(alamat) => api::akun(&alamat).await,
                None => Err(crate::api::GalatJaringan::Api {
                    kode: "PARAMETER_TIDAK_VALID".to_string(),
                    pesan: "Alamat akun pada halaman ini tidak terbaca.".to_string(),
                }),
            }
        }
    });

    let klaim_faucet = move |_| {
        let Some(alamat) = alamat.get_untracked() else {
            return;
        };
        if memproses.get_untracked() {
            return;
        }
        memproses.set(true);

        spawn_local(async move {
            match api::faucet(&alamat).await {
                Ok(respon) => toko.sukses(format!(
                    "{} dikirim ke faucet. Transaksi akan masuk blok berikutnya.",
                    format::nusa(respon.jumlah)
                )),
                Err(galat) => toko.galat(galat.pesan()),
            }
            memproses.set(false);
            sumber.refetch();
        });
    };

    view! {
        <div class="kepala-halaman">
            <div class="judul">
                <h1>"Akun"</h1>
                <p class="keterangan">
                    {move || match alamat.get() {
                        Some(alamat) => alamat,
                        None => "Alamat tidak dikenal".to_string(),
                    }}
                </p>
            </div>
            <div class="kepala-aksi">
                <Tautan jalur="/dompet" kelas="tombol tombol-hantu tombol-kecil">
                    <Ikon jalur=ikon::DOMPET ukuran=14 />
                    <span>"Buka dompet"</span>
                </Tautan>
                <button
                    type="button"
                    class="tombol tombol-utama tombol-kecil"
                    disabled=move || memproses.get()
                    on:click=klaim_faucet
                >
                    <Ikon jalur=ikon::FAUCET ukuran=14 />
                    <span>"Klaim faucet"</span>
                </button>
            </div>
        </div>

        {move || match sumber.get() {
            None => view! { <Rangka baris=7 /> }.into_any(),
            Some(Err(galat)) => view! { <KotakGalat galat=galat /> }.into_any(),
            Some(Ok(info)) => {
                let jumlah_riwayat = info.riwayat.len();
                let riwayat = info
                    .riwayat
                    .clone()
                    .into_iter()
                    .map(|catatan| {
                        let jalur = format!("/transaksi/{}", catatan.hash);
                        let jalur_blok = format!("/blok/{}", catatan.blok);
                        let (arah, kelas) = if catatan.keluar {
                            ("keluar", "bahaya")
                        } else {
                            ("masuk", "sukses")
                        };

                        view! {
                            <tr>
                                <td>
                                    <Lencana jenis=kelas>{arah}</Lencana>
                                </td>
                                <td>
                                    <Tautan jalur=jalur kelas="tabel-tautan">
                                        <span class="hash-pendek">{format::hash_pendek(&catatan.hash)}</span>
                                    </Tautan>
                                </td>
                                <td><Alamat alamat=catatan.lawan.clone() /></td>
                                <td class="kanan">{format::nusa(catatan.jumlah)}</td>
                                <td>
                                    <Tautan jalur=jalur_blok kelas="tabel-tautan">
                                        {format!("#{}", format::angka(catatan.blok))}
                                    </Tautan>
                                </td>
                                <td>{format::relatif(catatan.waktu)}</td>
                            </tr>
                        }
                    })
                    .collect_view();

                view! {
                    <div class="petak-stat" style="grid-template-columns: repeat(3, minmax(0, 1fr))">
                        <div class="stat">
                            <div class="stat-label">
                                <Ikon jalur=ikon::DOMPET ukuran=13 />
                                <span>"Saldo"</span>
                            </div>
                            <div class="stat-nilai">
                                <span>{format::nusa_tanpa_satuan(info.saldo)}</span>
                                <span class="satuan">"NUSA"</span>
                            </div>
                            <div class="stat-catatan">
                                "Nonce berikutnya " <b>{info.nonce + 1}</b>
                            </div>
                        </div>
                        <div class="stat">
                            <div class="stat-label">
                                <Ikon jalur=ikon::NAIK ukuran=13 />
                                <span>"Total diterima"</span>
                            </div>
                            <div class="stat-nilai">
                                <span>{format::nusa_tanpa_satuan(info.diterima)}</span>
                                <span class="satuan">"NUSA"</span>
                            </div>
                            <div class="stat-catatan">
                                <b>{info.jumlah_transaksi_masuk}</b> " transaksi masuk"
                            </div>
                        </div>
                        <div class="stat">
                            <div class="stat-label">
                                <Ikon jalur=ikon::TURUN ukuran=13 />
                                <span>"Total dikirim"</span>
                            </div>
                            <div class="stat-nilai">
                                <span>{format::nusa_tanpa_satuan(info.dikirim)}</span>
                                <span class="satuan">"NUSA"</span>
                            </div>
                            <div class="stat-catatan">
                                <b>{info.jumlah_transaksi_keluar}</b> " transaksi keluar"
                            </div>
                        </div>
                    </div>

                    <Kartu>
                        <KepalaKartu judul="Rincian akun" ikon=ikon::AKUN>
                            <Lencana jenis="info">"akun buku besar"</Lencana>
                        </KepalaKartu>
                        <div class="kartu-isi rapat">
                            <Rincian>
                                <RincianItem label="Alamat" mono=true penuh=true>
                                    <Hash nilai=info.alamat.clone() />
                                </RincianItem>
                                <RincianItem label="Saldo">
                                    {format::nusa(info.saldo)}
                                </RincianItem>
                                <RincianItem label="Total biaya dibayar">
                                    {format::nusa(info.total_biaya)}
                                </RincianItem>
                                <RincianItem label="Nonce terakhir" mono=true>
                                    {info.nonce.to_string()}
                                </RincianItem>
                                <RincianItem label="Transaksi tercatat">
                                    {format!("{} masuk · {} keluar", info.jumlah_transaksi_masuk, info.jumlah_transaksi_keluar)}
                                </RincianItem>
                            </Rincian>
                        </div>
                    </Kartu>

                    <div style="margin-top: 16px">
                        <Kartu>
                            <KepalaKartu judul="Riwayat transaksi" ikon=ikon::TRANSAKSI>
                                <span class="redup">
                                    {format!("{} transaksi terakhir", jumlah_riwayat)}
                                </span>
                            </KepalaKartu>
                            {if info.riwayat.is_empty() {
                                view! {
                                    <div class="kartu-isi">
                                        <Kosong
                                            judul="Belum ada transaksi"
                                            teks="Akun ini belum pernah menerima atau mengirim nilai. Klaim faucet untuk mendapatkan koin uji coba."
                                            ikon=ikon::TRANSAKSI
                                        />
                                    </div>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <div class="tabel-wadah">
                                        <table class="tabel">
                                            <thead>
                                                <tr>
                                                    <th>"Arah"</th>
                                                    <th>"Hash"</th>
                                                    <th>"Lawan"</th>
                                                    <th class="kanan">"Nilai"</th>
                                                    <th>"Blok"</th>
                                                    <th>"Waktu"</th>
                                                </tr>
                                            </thead>
                                            <tbody>{riwayat}</tbody>
                                        </table>
                                    </div>
                                }
                                    .into_any()
                            }}
                        </Kartu>
                    </div>
                }
                    .into_any()
            }
        }}
    }
}
