//! Halaman tentang: maksud proyek dan batas kemampuannya.

use leptos::prelude::*;

use crate::komponen::elemen::{Kartu, KepalaHalaman, KepalaKartu, Lencana, Pemberitahuan, Tautan};
use crate::komponen::ikon::{self, Ikon};

/// Satu butir daftar kemampuan.
struct Butir {
    /// Judul butir.
    judul: &'static str,
    /// Penjelasan singkat.
    teks: &'static str,
}

/// Hal yang sudah diimplementasikan.
const SUDAH: &[Butir] = &[
    Butir {
        judul: "Encoding kanonikal berversi",
        teks: "Hash blok dan transaksi dihitung dari encoding biner berversi, bukan dari JSON. Urutan field dan panjang string bersifat pasti, sehingga dua implementasi menghasilkan hash yang sama.",
    },
    Butir {
        judul: "Pohon Merkle dengan bukti inklusi",
        teks: "Akar transaksi adalah akar pohon Merkle dengan pemisahan domain daun dan simpul. Setiap transaksi memiliki bukti inklusi yang dapat diverifikasi ulang.",
    },
    Butir {
        judul: "Tanda tangan Ed25519",
        teks: "Transaksi transfer ditandatangani di perangkat pengguna. Node memverifikasi tanda tangan sebelum menerima transaksi ke mempool.",
    },
    Butir {
        judul: "Nilai token bilangan bulat",
        teks: "Seluruh nilai disimpan sebagai bilangan bulat dalam satuan terkecil. Tidak ada bilangan pecahan yang dipakai untuk menghitung saldo.",
    },
    Butir {
        judul: "Kesulitan yang menyesuaikan",
        teks: "Kesulitan ditinjau ulang setiap enam blok dan dibatasi pada rentang minimum dan maksimum agar tidak melonjak.",
    },
    Butir {
        judul: "Penyimpanan tahan restart",
        teks: "Blok, transaksi, akun, dan mempool disimpan pada basis data tertanam. Indeks dapat dibangun ulang dari data blok yang otoritatif.",
    },
    Butir {
        judul: "Mempool dengan kebijakan biaya",
        teks: "Mempool menerapkan batas kapasitas, biaya minimum, kedaluwarsa, dan urutan nonce per pengirim.",
    },
    Butir {
        judul: "API dan realtime",
        teks: "API JSON berversi dengan paginasi, pembatas laju, skema galat, dan langganan WebSocket untuk peristiwa node.",
    },
];

/// Hal yang belum ada dan tidak diklaim ada.
const BELUM: &[Butir] = &[
    Butir {
        judul: "Jaringan peer-to-peer",
        teks: "Node ini berjalan sendiri. Tidak ada lapisan gossip, sinkronisasi antar node, atau konsensus multi-node. Karena itu proyek ini tidak boleh disebut terdesentralisasi.",
    },
    Butir {
        judul: "Dompet perangkat keras",
        teks: "Dompet berjalan di peramban dan menyimpan kunci pada penyimpanan lokal tanpa enkripsi. Ini memadai untuk testnet, bukan untuk aset bernilai nyata.",
    },
    Butir {
        judul: "Audit keamanan",
        teks: "Belum ada audit pihak ketiga. Kode ditulis sebagai bahan belajar dan eksperimen, bukan untuk produksi.",
    },
    Butir {
        judul: "Autentikasi endpoint kendali",
        teks: "Endpoint penambangan belum memakai autentikasi karena ditujukan untuk node lokal. Ini harus ditambahkan sebelum node diekspos ke publik.",
    },
];

/// Satu butir dalam daftar.
fn butir(item: &'static Butir) -> impl IntoView {
    view! {
        <li>
            <b>{item.judul}</b>
            " — "
            {item.teks}
        </li>
    }
}

/// Halaman tentang.
#[component]
pub fn HalamanTentang() -> impl IntoView {
    let sudah = SUDAH.iter().map(butir).collect_view();
    let belum = BELUM.iter().map(butir).collect_view();

    view! {
        <KepalaHalaman
            judul="Tentang NusaChain"
            keterangan="Proyek blockchain edukatif berbahasa Indonesia: rantai blok yang benar-benar berjalan, dengan konsensus, penyimpanan, API, dan antarmuka yang dapat diperiksa sendiri."
        >
            <Tautan jalur="/pengembang" kelas="tombol tombol-hantu tombol-kecil">
                <Ikon jalur=ikon::PENGEMBANG ukuran=14 />
                <span>"Portal pengembang"</span>
            </Tautan>
        </KepalaHalaman>

        <div class="merek-panggung">
            <img
                src="/logo-nusachain.png"
                alt="NusaChain — Ekosistem Blockchain Indonesia"
                width="520"
                height="332"
            />
        </div>

        <div class="grid-samping">
            <Kartu>
                <KepalaKartu judul="Maksud proyek" ikon=ikon::INFO>{""}</KepalaKartu>
                <div class="kartu-isi tumpuk">
                    <p>
                        "NusaChain dibuat untuk menunjukkan bagaimana sebuah rantai blok bekerja dari dalam: bagaimana blok dihubungkan, bagaimana transaksi ditandatangani dan diverifikasi, bagaimana kesulitan menyesuaikan diri, dan bagaimana data bertahan setelah node dimulai ulang."
                    </p>
                    <p>
                        "Semua angka pada antarmuka berasal dari node yang sedang berjalan. Tidak ada data contoh, tidak ada aktivitas palsu, dan tidak ada grafik hiasan."
                    </p>
                    <p class="redup">
                        "Proyek ini adalah alat belajar. Ia tidak menawarkan jaminan keamanan, tidak diaudit, dan tidak dimaksudkan untuk menyimpan nilai nyata."
                    </p>
                </div>
            </Kartu>

            <Kartu>
                <KepalaKartu judul="Tumpukan teknologi" ikon=ikon::LAPISAN>
                    <Lencana jenis="aksen">"Rust"</Lencana>
                </KepalaKartu>
                <div class="kartu-isi tumpuk">
                    <ul>
                        <li><b>"Inti"</b> " — Rust, Ed25519, SHA-256, pohon Merkle, proof-of-work"</li>
                        <li><b>"Penyimpanan"</b> " — basis data tertanam dengan transaksi ACID"</li>
                        <li><b>"Node"</b> " — Tokio, penambangan yang dapat dibatalkan"</li>
                        <li><b>"API"</b> " — Axum, WebSocket, pembatas laju"</li>
                        <li><b>"Antarmuka"</b> " — Leptos, WebAssembly, tanpa JavaScript framework"</li>
                    </ul>
                </div>
            </Kartu>
        </div>

        <div class="grid-2" style="margin-top: 16px">
            <Kartu>
                <KepalaKartu judul="Yang sudah berjalan" ikon=ikon::PERIKSA>
                    <Lencana jenis="sukses">{SUDAH.len().to_string()}</Lencana>
                </KepalaKartu>
                <div class="kartu-isi">
                    <ul class="daftar-butir">{sudah}</ul>
                </div>
            </Kartu>

            <Kartu>
                <KepalaKartu judul="Yang belum ada" ikon=ikon::PERINGATAN>
                    <Lencana jenis="peringatan">{BELUM.len().to_string()}</Lencana>
                </KepalaKartu>
                <div class="kartu-isi">
                    <ul class="daftar-butir">{belum}</ul>
                </div>
            </Kartu>
        </div>

        <div style="margin-top: 16px">
            <Pemberitahuan jenis="peringatan">
                <strong>"Jangan memakai NusaChain untuk aset nyata. "</strong>
                "Kunci privat dompet disimpan tanpa enkripsi di peramban, node berjalan sebagai satu proses tunggal, dan belum ada audit keamanan independen."
            </Pemberitahuan>
        </div>
    }
}
