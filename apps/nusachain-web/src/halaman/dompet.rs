//! Halaman dompet non-kustodian.
//!
//! Kunci privat dibuat dan disimpan sepenuhnya di peramban melalui
//! `localStorage`, lalu dipakai untuk menandatangani transaksi secara lokal.
//! Node hanya menerima transaksi yang sudah ditandatangani, sehingga kunci
//! privat tidak pernah meninggalkan perangkat pengguna.

use leptos::prelude::*;
use leptos::task::spawn_local;

use nusachain_core::dompet::Dompet;
use nusachain_core::konstanta::BIAYA_MINIMUM;
use nusachain_core::transaksi::{apakah_alamat_valid, Transaksi};

use crate::api;
use crate::dom;
use crate::format;
use crate::komponen::elemen::{
    Hash, Kartu, KepalaHalaman, KepalaKartu, Kosong, Lencana, Pemberitahuan, Rincian, RincianItem,
    Tautan,
};
use crate::komponen::ikon::{self, Ikon};
use crate::komponen::toast;
use crate::realtime::Realtime;

/// Biaya transaksi bawaan pada formulir, dalam satuan terkecil.
const BIAYA_BAWAAN: u64 = BIAYA_MINIMUM;

/// Halaman dompet.
#[component]
pub fn HalamanDompet() -> impl IntoView {
    let realtime = use_context::<Realtime>().expect("status realtime belum disediakan");
    let toko = toast::pakai_toast();

    let kunci = RwSignal::new(dom::muat_lokal(dom::KUNCI_DOMPET));
    let memproses = RwSignal::new(false);
    let tampil_kunci = RwSignal::new(false);
    let konfirmasi_hapus = RwSignal::new(false);
    let masukan_impor = RwSignal::new(String::new());
    let nonce_tambahan = RwSignal::new(0u64);

    let penerima = RwSignal::new(String::new());
    let jumlah = RwSignal::new(String::new());
    let biaya = RwSignal::new(format::nusa_tanpa_satuan(BIAYA_BAWAAN));

    let alamat = Memo::new(move |_| {
        kunci
            .get()
            .and_then(|teks| Dompet::dari_kunci_privat_hex(&teks).ok())
            .map(|dompet| dompet.alamat_hex())
    });

    let info = LocalResource::new(move || {
        let _ = realtime.versi.get();
        let alamat = alamat.get();
        async move {
            match alamat {
                Some(alamat) => Some(api::akun(&alamat).await),
                None => None,
            }
        }
    });

    // Data akun yang sudah dibuka dari amplop respons, siap dipakai tampilan.
    let akun = Memo::new(move |_| info.get().flatten().and_then(|hasil| hasil.ok()));

    let saldo = Memo::new(move |_| akun.get().map(|data| data.saldo).unwrap_or(0));

    let buat_dompet = move |_| {
        let dompet = Dompet::buat_baru();
        let hex = dompet.kunci_privat_hex();
        dom::simpan_lokal(dom::KUNCI_DOMPET, &hex);
        kunci.set(Some(hex));
        nonce_tambahan.set(0);
        toko.sukses("Dompet baru dibuat dan disimpan di peramban ini.");
    };

    let impor_dompet = move |_| {
        let teks = masukan_impor.get_untracked().trim().to_lowercase();
        match Dompet::dari_kunci_privat_hex(&teks) {
            Ok(dompet) => {
                let hex = dompet.kunci_privat_hex();
                dom::simpan_lokal(dom::KUNCI_DOMPET, &hex);
                kunci.set(Some(hex));
                masukan_impor.set(String::new());
                nonce_tambahan.set(0);
                toko.sukses("Dompet berhasil diimpor.");
            }
            Err(_) => toko.galat("Kunci privat harus 64 karakter heksadesimal."),
        }
    };

    let hapus_dompet = move |_| {
        dom::hapus_lokal(dom::KUNCI_DOMPET);
        kunci.set(None);
        konfirmasi_hapus.set(false);
        tampil_kunci.set(false);
        toko.info("Dompet dihapus dari peramban ini.");
    };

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
                    "{} dikirim. Tunggu blok berikutnya agar saldo bertambah.",
                    format::nusa(respon.jumlah)
                )),
                Err(galat) => toko.galat(galat.pesan()),
            }
            memproses.set(false);
            info.refetch();
        });
    };

    let kirim = move |_| {
        let Some(kunci_hex) = kunci.get_untracked() else {
            toko.galat("Buat atau impor dompet terlebih dahulu.");
            return;
        };

        let Ok(dompet) = Dompet::dari_kunci_privat_hex(&kunci_hex) else {
            toko.galat("Kunci privat yang tersimpan tidak dapat dibaca.");
            return;
        };

        let pengirim = dompet.alamat_hex();
        let tujuan = penerima.get_untracked().trim().to_lowercase();

        if !apakah_alamat_valid(&tujuan) {
            toko.galat("Alamat penerima harus 64 karakter heksadesimal huruf kecil.");
            return;
        }
        if tujuan == pengirim {
            toko.galat("Tidak dapat mengirim ke alamat sendiri.");
            return;
        }

        let Some(nilai) = format::urai_nusa(&jumlah.get_untracked()) else {
            toko.galat("Jumlah tidak valid. Gunakan angka, misalnya 1,5.");
            return;
        };
        if nilai == 0 {
            toko.galat("Jumlah harus lebih besar dari nol.");
            return;
        }

        let ongkos = format::urai_nusa(&biaya.get_untracked()).unwrap_or(BIAYA_BAWAAN);
        if ongkos < BIAYA_MINIMUM {
            toko.galat(format!(
                "Biaya minimum adalah {} NUSA.",
                format::nusa(BIAYA_MINIMUM)
            ));
            return;
        }

        let nonce = akun.get_untracked().map(|data| data.nonce + 1).unwrap_or(1)
            + nonce_tambahan.get_untracked();

        let mut transaksi = Transaksi::buat_transfer(pengirim, tujuan, nilai, ongkos, nonce);
        if let Err(galat) = dompet.tanda_tangani(&mut transaksi) {
            toko.galat(format!("Gagal menandatangani transaksi: {galat}"));
            return;
        }

        if memproses.get_untracked() {
            return;
        }
        memproses.set(true);

        spawn_local(async move {
            match api::kirim_transaksi(&transaksi).await {
                Ok(terkirim) => {
                    nonce_tambahan.update(|tambahan| *tambahan += 1);
                    penerima.set(String::new());
                    jumlah.set(String::new());
                    toko.sukses(format!(
                        "Transaksi {} diterima mempool.",
                        format::hash_pendek(&terkirim.hash)
                    ));
                }
                Err(galat) => toko.galat(galat.pesan()),
            }
            memproses.set(false);
            info.refetch();
        });
    };

    view! {
        <KepalaHalaman
            judul="Dompet"
            keterangan="Dompet non-kustodian yang berjalan di peramban. Kunci privat tidak pernah dikirim ke node."
        >
            <Tautan jalur="/pengembang" kelas="tombol tombol-hantu tombol-kecil">
                <Ikon jalur=ikon::BUKU ukuran=14 />
                <span>"Dokumentasi API"</span>
            </Tautan>
        </KepalaHalaman>

        <Pemberitahuan jenis="peringatan">
            <strong>"Hanya untuk testnet. "</strong>
            "Kunci privat disimpan tanpa enkripsi pada penyimpanan lokal peramban ini. Jangan pernah memakai dompet ini untuk aset bernilai nyata, dan jangan menempelkan kunci privat yang Anda pakai di tempat lain."
        </Pemberitahuan>

        <div style="margin-top: 16px">
            {move || {
                if kunci.get().is_none() {
                    view! {
                        <div class="grid-2">
                            <Kartu>
                                <KepalaKartu judul="Buat dompet baru" ikon=ikon::DOMPET>
                                    <Lencana jenis="aksen">"Ed25519"</Lencana>
                                </KepalaKartu>
                                <div class="kartu-isi tumpuk">
                                    <p class="redup">
                                        "Kunci privat dibuat memakai sumber acak kriptografis peramban, lalu disimpan pada perangkat ini saja."
                                    </p>
                                    <button
                                        type="button"
                                        class="tombol tombol-utama"
                                        on:click=buat_dompet
                                    >
                                        <Ikon jalur=ikon::KUNCI ukuran=15 />
                                        <span>"Buat dompet"</span>
                                    </button>
                                </div>
                            </Kartu>

                            <Kartu>
                                <KepalaKartu judul="Impor dompet" ikon=ikon::UNDUH>
                                    <span class="redup">"64 karakter hex"</span>
                                </KepalaKartu>
                                <div class="kartu-isi tumpuk">
                                    <div class="bidang">
                                        <label>"Kunci privat"</label>
                                        <input
                                            class="masukan mono"
                                            type="password"
                                            autocomplete="off"
                                            spellcheck="false"
                                            placeholder="64 karakter heksadesimal"
                                            prop:value=move || masukan_impor.get()
                                            on:input=move |ev| masukan_impor.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <button
                                        type="button"
                                        class="tombol tombol-hantu"
                                        on:click=impor_dompet
                                    >
                                        <span>"Impor"</span>
                                    </button>
                                </div>
                            </Kartu>
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div class="tumpuk">
                            <Kartu>
                                <KepalaKartu judul="Dompet aktif" ikon=ikon::DOMPET>
                                    <Lencana jenis="sukses">"terkunci di peramban"</Lencana>
                                </KepalaKartu>
                                <div class="kartu-isi tumpuk">
                                    <div class="dompet-alamat">
                                        <span class="dompet-alamat-teks">
                                            {move || alamat.get().unwrap_or_default()}
                                        </span>
                                        <button
                                            type="button"
                                            class="tombol tombol-hantu tombol-kecil"
                                            on:click=move |_| {
                                                let Some(alamat) = alamat.get_untracked() else {
                                                    return;
                                                };
                                                spawn_local(async move {
                                                    if dom::salin_ke_papan(&alamat).await {
                                                        toko.sukses("Alamat disalin.");
                                                    }
                                                });
                                            }
                                        >
                                            <Ikon jalur=ikon::SALIN ukuran=13 />
                                            <span>"Salin"</span>
                                        </button>
                                    </div>

                                    <div class="saldo-besar">
                                        <span>{move || format::nusa_tanpa_satuan(saldo.get())}</span>
                                        <span class="satuan">"NUSA"</span>
                                    </div>

                                    <div class="kepala-aksi">
                                        <button
                                            type="button"
                                            class="tombol tombol-hantu tombol-kecil"
                                            disabled=move || memproses.get()
                                            on:click=klaim_faucet
                                        >
                                            <Ikon jalur=ikon::FAUCET ukuran=13 />
                                            <span>"Klaim faucet"</span>
                                        </button>
                                        <button
                                            type="button"
                                            class="tombol tombol-hantu tombol-kecil"
                                            on:click=move |_| tampil_kunci.update(|tampil| *tampil = !*tampil)
                                        >
                                            <Ikon jalur=ikon::KUNCI ukuran=13 />
                                            <span>
                                                {move || if tampil_kunci.get() {
                                                    "Sembunyikan kunci"
                                                } else {
                                                    "Tampilkan kunci"
                                                }}
                                            </span>
                                        </button>
                                        <button
                                            type="button"
                                            class="tombol tombol-bahaya tombol-kecil"
                                            on:click=move |_| konfirmasi_hapus.set(true)
                                        >
                                            <span>"Hapus dompet"</span>
                                        </button>
                                    </div>

                                    {move || if tampil_kunci.get() {
                                        let teks = kunci.get().unwrap_or_default();
                                        view! {
                                            <div class="tumpuk">
                                                <Pemberitahuan jenis="bahaya">
                                                    "Siapa pun yang melihat kunci ini dapat menguasai seluruh saldo dompet. Simpan hanya di tempat aman."
                                                </Pemberitahuan>
                                                <div class="kunci-privat">{teks}</div>
                                            </div>
                                        }
                                            .into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </div>
                            </Kartu>

                            <Kartu>
                                <KepalaKartu judul="Kirim NUSA" ikon=ikon::TRANSAKSI>
                                    <span class="redup">
                                        {move || format!(
                                            "nonce berikutnya {}",
                                            akun.get().map(|data| data.nonce + 1).unwrap_or(1)
                                                + nonce_tambahan.get(),
                                        )}
                                    </span>
                                </KepalaKartu>
                                <div class="kartu-isi tumpuk">
                                    <div class="bidang">
                                        <label>"Alamat penerima"</label>
                                        <input
                                            class="masukan mono"
                                            type="text"
                                            autocomplete="off"
                                            spellcheck="false"
                                            placeholder="64 karakter heksadesimal"
                                            prop:value=move || penerima.get()
                                            on:input=move |ev| penerima.set(event_target_value(&ev))
                                        />
                                        <span class="petunjuk">
                                            "Alamat adalah kunci publik Ed25519, bukan nama pengguna."
                                        </span>
                                    </div>

                                    <div class="bidang-baris">
                                        <div class="bidang">
                                            <label>"Jumlah (NUSA)"</label>
                                            <input
                                                class="masukan"
                                                type="text"
                                                inputmode="decimal"
                                                autocomplete="off"
                                                placeholder="0,0"
                                                prop:value=move || jumlah.get()
                                                on:input=move |ev| jumlah.set(event_target_value(&ev))
                                            />
                                        </div>
                                        <div class="bidang">
                                            <label>"Biaya (NUSA)"</label>
                                            <input
                                                class="masukan"
                                                type="text"
                                                inputmode="decimal"
                                                autocomplete="off"
                                                prop:value=move || biaya.get()
                                                on:input=move |ev| biaya.set(event_target_value(&ev))
                                            />
                                            <span class="petunjuk">
                                                {format!("Minimum {}", format::nusa(BIAYA_MINIMUM))}
                                            </span>
                                        </div>
                                    </div>

                                    <button
                                        type="button"
                                        class="tombol tombol-utama"
                                        disabled=move || memproses.get()
                                        on:click=kirim
                                    >
                                        <Ikon jalur=ikon::TRANSAKSI ukuran=15 />
                                        <span>
                                            {move || if memproses.get() {
                                                "Memproses…"
                                            } else {
                                                "Tandatangani dan kirim"
                                            }}
                                        </span>
                                    </button>
                                </div>
                            </Kartu>

                            <Kartu>
                                <KepalaKartu judul="Rincian akun" ikon=ikon::AKUN>{""}</KepalaKartu>
                                <div class="kartu-isi rapat">
                                    <Rincian>
                                        <RincianItem label="Alamat" mono=true penuh=true>
                                            {move || match alamat.get() {
                                                Some(alamat) => view! { <Hash nilai=alamat /> }.into_any(),
                                                None => view! { <span class="redup">"—"</span> }.into_any(),
                                            }}
                                        </RincianItem>
                                        <RincianItem label="Saldo">
                                            {move || format::nusa(saldo.get())}
                                        </RincianItem>
                                        <RincianItem label="Nonce terakhir" mono=true>
                                            {move || akun
                                                .get()
                                                .map(|data| data.nonce.to_string())
                                                .unwrap_or_else(|| "0".to_string())}
                                        </RincianItem>
                                        <RincianItem label="Transaksi masuk">
                                            {move || akun
                                                .get()
                                                .map(|data| data.jumlah_transaksi_masuk.to_string())
                                                .unwrap_or_else(|| "0".to_string())}
                                        </RincianItem>
                                        <RincianItem label="Transaksi keluar">
                                            {move || akun
                                                .get()
                                                .map(|data| data.jumlah_transaksi_keluar.to_string())
                                                .unwrap_or_else(|| "0".to_string())}
                                        </RincianItem>
                                    </Rincian>
                                </div>
                            </Kartu>

                            {move || match info.get() {
                                Some(Some(Ok(data))) if data.riwayat.is_empty() => {
                                    view! {
                                        <Kartu>
                                            <div class="kartu-isi">
                                                <Kosong
                                                    judul="Belum ada riwayat"
                                                    teks="Klaim faucet testnet untuk mendapatkan koin uji coba pertama Anda."
                                                    ikon=ikon::TRANSAKSI
                                                />
                                            </div>
                                        </Kartu>
                                    }
                                        .into_any()
                                }
                                _ => ().into_any(),
                            }}
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>

        <Show when=move || konfirmasi_hapus.get()>
            <div class="latar-modal" on:click=move |_| konfirmasi_hapus.set(false)>
                <div class="modal" on:click=|ev| ev.stop_propagation()>
                    <div class="modal-kepala">
                        <h3>"Hapus dompet dari peramban?"</h3>
                    </div>
                    <div class="modal-isi">
                        <p>
                            "Kunci privat akan dihapus dari penyimpanan lokal. Tanpa cadangan kunci, saldo pada alamat ini tidak dapat diakses lagi."
                        </p>
                    </div>
                    <div class="modal-kaki">
                        <button
                            type="button"
                            class="tombol tombol-hantu"
                            on:click=move |_| konfirmasi_hapus.set(false)
                        >
                            "Batal"
                        </button>
                        <button type="button" class="tombol tombol-bahaya" on:click=hapus_dompet>
                            "Hapus permanen"
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
