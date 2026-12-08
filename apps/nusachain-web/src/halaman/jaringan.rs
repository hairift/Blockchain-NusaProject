//! Halaman statistik dan kesehatan node.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::format;
use crate::komponen::elemen::{
    Hash, Kartu, KepalaHalaman, KepalaKartu, KotakGalat, Lencana, Rangka, Rincian, RincianItem,
    Stat, Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::toast;
use crate::realtime::Realtime;

/// Halaman statistik jaringan.
#[component]
pub fn HalamanJaringan() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let toko = toast::pakai_toast();
    let otomatis = RwSignal::new(false);
    let memproses = RwSignal::new(false);

    let sumber = LocalResource::new(move || {
        let _ = realtime.versi.get();
        async move {
            let statistik = api::statistik_jaringan().await;
            let mempool = api::mempool().await;
            let kesehatan = api::kesehatan().await;
            (statistik, mempool, kesehatan)
        }
    });

    // Sinkronkan sakelar penambang otomatis dengan keadaan node.
    Effect::new(move |_| {
        if let Some((Ok(data), _, _)) = sumber.get() {
            otomatis.set(data.penambangan_otomatis);
        }
    });

    let ubah_otomatis = move |_| {
        if memproses.get_untracked() {
            return;
        }
        let target = !otomatis.get_untracked();
        memproses.set(true);

        spawn_local(async move {
            match api::penambangan_otomatis(target).await {
                Ok(_) => {
                    otomatis.set(target);
                    toko.sukses(if target {
                        "Penambang otomatis diaktifkan."
                    } else {
                        "Penambang otomatis dimatikan."
                    });
                }
                Err(galat) => toko.galat(galat.pesan()),
            }
            memproses.set(false);
            sumber.refetch();
        });
    };

    view! {
        <KepalaHalaman
            judul="Statistik Node"
            keterangan="Angka teknis langsung dari node yang melayani antarmuka ini, termasuk antrean mempool dan jalur basis data."
        >
            <button
                type="button"
                class="tombol tombol-hantu tombol-kecil"
                disabled=move || memproses.get()
                on:click=ubah_otomatis
            >
                <Ikon jalur=ikon::TAMBANG ukuran=14 />
                <span>
                    {move || if otomatis.get() {
                        "Matikan penambang otomatis"
                    } else {
                        "Aktifkan penambang otomatis"
                    }}
                </span>
            </button>
            <button
                type="button"
                class="tombol tombol-hantu tombol-kecil"
                on:click=move |_| sumber.refetch()
            >
                <Ikon jalur=ikon::MUAT_ULANG ukuran=14 />
                <span>"Segarkan"</span>
            </button>
        </KepalaHalaman>

        {move || match sumber.get() {
            None => view! { <Rangka baris=9 /> }.into_any(),
            Some((Err(galat), _, _)) => view! { <KotakGalat galat=galat /> }.into_any(),
            Some((Ok(data), mempool, kesehatan)) => {
                let lencana_mempool = match &mempool {
                    Ok(isi) => Some(format!("{} / {}", isi.jumlah, isi.kapasitas)),
                    Err(_) => None,
                };

                view! {
                    <div class="petak-stat">
                        <Stat
                            label="Ketinggian"
                            nilai=format::angka(data.tinggi)
                            satuan="blok"
                            ikon=ikon::BLOK
                            catatan=format!("{} blok tersimpan", format::angka(data.jumlah_blok as u64))
                        />
                        <Stat
                            label="Kesulitan"
                            nilai=data.kesulitan.to_string()
                            satuan="nol hex"
                            ikon=ikon::TAMBANG
                            catatan=format!("Berikutnya {}", data.kesulitan_berikutnya)
                        />
                        <Stat
                            label="Perkiraan hash"
                            nilai=format::angka(data.perkiraan_hash_per_blok)
                            satuan="per blok"
                            ikon=ikon::NAIK
                            catatan=format!(
                                "Sekitar {} pada target {} detik",
                                format::laju_hash(
                                    data.perkiraan_hash_per_blok as f64
                                        / data.waktu_blok_target.max(1) as f64
                                ),
                                data.waktu_blok_target,
                            )
                        />
                        <Stat
                            label="Transaksi tertunda"
                            nilai=data.transaksi_tertunda.to_string()
                            satuan="di mempool"
                            ikon=ikon::JAM
                            catatan=format!(
                                "{} transaksi terkonfirmasi",
                                format::angka(data.jumlah_transaksi),
                            )
                        />
                    </div>

                    <div class="grid-samping">
                        <Kartu>
                            <KepalaKartu judul="Identitas jaringan" ikon=ikon::JARINGAN>
                                <Lencana jenis=if realtime.terhubung.get() { "sukses" } else { "peringatan" }>
                                    {move || if realtime.terhubung.get() { "realtime aktif" } else { "realtime terputus" }}
                                </Lencana>
                            </KepalaKartu>
                            <div class="kartu-isi rapat">
                                <Rincian>
                                    <RincianItem label="Nama jaringan">{data.id_jaringan.clone()}</RincianItem>
                                    <RincianItem label="Versi node" mono=true>{data.versi.clone()}</RincianItem>
                                    <RincianItem label="Mode jaringan">{data.mode_jaringan.clone()}</RincianItem>
                                    <RincianItem label="Jumlah peer">
                                        {data.jumlah_peer.to_string()}
                                    </RincianItem>
                                    <RincianItem label="Faucet">
                                        <Lencana jenis=if data.faucet_aktif { "sukses" } else { "netral" }>
                                            {if data.faucet_aktif { "aktif" } else { "nonaktif" }}
                                        </Lencana>
                                    </RincianItem>
                                    <RincianItem label="Penambang otomatis">
                                        <Lencana jenis=if data.penambangan_otomatis { "sukses" } else { "netral" }>
                                            {if data.penambangan_otomatis { "aktif" } else { "nonaktif" }}
                                        </Lencana>
                                    </RincianItem>
                                    <RincianItem label="Sedang menambang">
                                        <Lencana jenis=if data.sedang_menambang { "aksen" } else { "netral" }>
                                            {if data.sedang_menambang { "ya" } else { "tidak" }}
                                        </Lencana>
                                    </RincianItem>
                                    <RincianItem label="Uptime">
                                        {format::durasi(data.uptime_detik)}
                                    </RincianItem>
                                </Rincian>
                            </div>
                        </Kartu>

                        <Kartu>
                            <KepalaKartu judul="Ekonomi dan penyimpanan" ikon=ikon::LAPISAN>{""}</KepalaKartu>
                            <div class="kartu-isi rapat">
                                <Rincian>
                                    <RincianItem label="Total suplai">
                                        {format::nusa(data.total_suplai)}
                                    </RincianItem>
                                    <RincianItem label="Hadiah blok berikutnya">
                                        {format::nusa(data.hadiah_blok)}
                                    </RincianItem>
                                    <RincianItem label="Rata-rata waktu blok">
                                        {match data.waktu_blok_rata_rata {
                                            Some(detik) => {
                                                format::durasi(detik.max(0.0).round() as i64)
                                            }
                                            None => "belum cukup data".to_string(),
                                        }}
                                    </RincianItem>
                                    <RincianItem label="Kerja kumulatif" mono=true>
                                        {format::hash_pendek(&data.kerja_kumulatif)}
                                    </RincianItem>
                                    <RincianItem label="Ukuran basis data">
                                        {format::ukuran_byte(data.ukuran_penyimpanan)}
                                    </RincianItem>
                                    <RincianItem label="Jalur data" mono=true>
                                        {data.jalur_data.clone()}
                                    </RincianItem>
                                    <RincianItem label="Akun tercatat">
                                        {format::angka(data.jumlah_akun as u64)}
                                    </RincianItem>
                                    <RincianItem label="Total transaksi">
                                        {format::angka(data.jumlah_transaksi)}
                                    </RincianItem>
                                </Rincian>
                            </div>
                        </Kartu>
                    </div>

                    <div class="grid-2" style="margin-top: 16px">
                        <Kartu>
                            <KepalaKartu judul="Antrean mempool" ikon=ikon::JAM>
                                {match lencana_mempool {
                                    Some(teks) => view! {
                                        <Lencana jenis="info">{teks}</Lencana>
                                    }
                                        .into_any(),
                                    None => view! { <Lencana jenis="bahaya">"tidak terbaca"</Lencana> }
                                        .into_any(),
                                }}
                            </KepalaKartu>
                            <div class="kartu-isi">
                                {match mempool {
                                    Ok(isi) => {
                                        let kosong = isi.entri.is_empty();
                                        let biaya_minimum = format::nusa(isi.biaya_minimum);
                                        let total_biaya = format::nusa(isi.total_biaya);

                                        let baris = isi
                                            .entri
                                            .into_iter()
                                            .take(8)
                                            .map(|entri| {
                                                let jalur = format!("/transaksi/{}", entri.transaksi.hash);
                                                let hash_teks = format::hash_pendek(&entri.transaksi.hash);
                                                let nilai = format::nusa(entri.transaksi.jumlah);
                                                let ongkos = format::nusa(entri.transaksi.biaya_transaksi);
                                                let masuk = format::relatif(entri.waktu_masuk);

                                                view! {
                                                    <tr>
                                                        <td>
                                                            <Tautan jalur=jalur kelas="tabel-tautan">
                                                                <span class="hash-pendek">{hash_teks}</span>
                                                            </Tautan>
                                                        </td>
                                                        <td class="kanan">{nilai}</td>
                                                        <td class="kanan">{ongkos}</td>
                                                        <td>{masuk}</td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view();

                                        view! {
                                            <div class="tumpuk">
                                                <Rincian>
                                                    <RincianItem label="Biaya minimum">{biaya_minimum}</RincianItem>
                                                    <RincianItem label="Total biaya antrean">{total_biaya}</RincianItem>
                                                </Rincian>
                                                {if kosong {
                                                    view! {
                                                        <p class="redup">
                                                            "Antrean kosong. Semua transaksi sudah masuk blok."
                                                        </p>
                                                    }
                                                        .into_any()
                                                } else {
                                                    view! {
                                                        <div class="tabel-wadah">
                                                            <table class="tabel">
                                                                <thead>
                                                                    <tr>
                                                                        <th>"Hash"</th>
                                                                        <th class="kanan">"Nilai"</th>
                                                                        <th class="kanan">"Biaya"</th>
                                                                        <th>"Masuk"</th>
                                                                    </tr>
                                                                </thead>
                                                                <tbody>{baris}</tbody>
                                                            </table>
                                                        </div>
                                                    }
                                                        .into_any()
                                                }}
                                            </div>
                                        }
                                            .into_any()
                                    }
                                    Err(galat) => view! { <KotakGalat galat=galat /> }.into_any(),
                                }}
                            </div>
                        </Kartu>

                        <Kartu>
                            <KepalaKartu judul="Kesehatan layanan" ikon=ikon::SAMBUNGAN>{""}</KepalaKartu>
                            <div class="kartu-isi rapat">
                                {match kesehatan {
                                    Ok(sehat) => view! {
                                        <Rincian>
                                            <RincianItem label="Status">
                                                <Lencana jenis=if sehat.status == "sehat" { "sukses" } else { "peringatan" }>
                                                    {sehat.status.clone()}
                                                </Lencana>
                                            </RincianItem>
                                            <RincianItem label="Versi" mono=true>{sehat.versi.clone()}</RincianItem>
                                            <RincianItem label="Jaringan">{sehat.jaringan.clone()}</RincianItem>
                                            <RincianItem label="Ketinggian">
                                                {format::angka(sehat.tinggi)}
                                            </RincianItem>
                                            <RincianItem label="Uptime">
                                                {format::durasi(sehat.uptime_detik)}
                                            </RincianItem>
                                            <RincianItem label="Pelanggan realtime">
                                                {sehat.pelanggan_realtime.to_string()}
                                            </RincianItem>
                                            <RincianItem label="Endpoint" mono=true penuh=true>
                                                <Hash nilai="/api/v1/health".to_string() />
                                            </RincianItem>
                                        </Rincian>
                                    }
                                        .into_any(),
                                    Err(galat) => view! { <KotakGalat galat=galat /> }.into_any(),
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
