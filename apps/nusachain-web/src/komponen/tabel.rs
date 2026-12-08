//! Kendali paginasi untuk daftar blok dan transaksi.

use leptos::prelude::*;

use crate::dom;
use crate::format;
use crate::komponen::ikon::{self, Ikon};
use crate::model::Meta;

/// Bilah paginasi dengan informasi rentang dan tombol navigasi.
#[component]
pub fn Paginasi(
    /// Halaman aktif. Mengubah nilai ini memicu pemuatan ulang data.
    halaman: RwSignal<usize>,
    /// Metadata paginasi dari API.
    meta: Meta,
) -> impl IntoView {
    let total_halaman = meta.total_halaman.max(1);
    let halaman_aktif = meta.halaman;
    let ada_sebelumnya = halaman_aktif > 1;
    let ada_berikutnya = halaman_aktif < total_halaman;

    let awal = (halaman_aktif - 1) * meta.per_halaman + 1;
    let akhir = (awal + meta.per_halaman - 1).min(meta.total);

    let ke = move |tujuan: usize| {
        halaman.set(tujuan);
        dom::gulir_ke_atas();
    };

    view! {
        <div class="paginasi">
            <div class="paginasi-info">
                "Menampilkan "
                <b>{format::angka(awal as u64)}</b>
                "–"
                <b>{format::angka(akhir as u64)}</b>
                " dari "
                <b>{format::angka(meta.total as u64)}</b>
                " · halaman "
                <b>{halaman_aktif}</b>
                "/"
                <b>{total_halaman}</b>
            </div>
            <div class="paginasi-aksi">
                <button
                    type="button"
                    class="tombol tombol-hantu tombol-kecil"
                    disabled=!ada_sebelumnya
                    on:click=move |_| ke(halaman_aktif.saturating_sub(1))
                >
                    <Ikon jalur=ikon::PANAH_KIRI ukuran=13 />
                    <span>"Sebelumnya"</span>
                </button>
                <button
                    type="button"
                    class="tombol tombol-hantu tombol-kecil"
                    disabled=!ada_berikutnya
                    on:click=move |_| ke(halaman_aktif + 1)
                >
                    <span>"Berikutnya"</span>
                    <Ikon jalur=ikon::PANAH_KANAN ukuran=13 />
                </button>
            </div>
        </div>
    }
}
