//! Halaman 404 untuk alamat yang tidak dikenal.

use leptos::prelude::*;

use crate::komponen::elemen::{Kartu, Kosong};
use crate::komponen::ikon;

/// Halaman tidak ditemukan.
#[component]
pub fn HalamanTidakDitemukan() -> impl IntoView {
    view! {
        <Kartu>
            <div class="kartu-isi">
                <Kosong
                    judul="Halaman tidak ditemukan"
                    teks="Alamat yang Anda buka tidak ada pada antarmuka ini. Periksa kembali tautannya, atau mulai dari dasbor."
                    ikon=ikon::BANTUAN
                    aksi_label="Kembali ke dasbor"
                    aksi_tautan="/"
                />
            </div>
        </Kartu>
    }
}
