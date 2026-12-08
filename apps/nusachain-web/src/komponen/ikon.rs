//! Ikon garis yang dipakai seluruh antarmuka.
//!
//! Semua ikon digambar pada kanvas 24×24 dengan garis 1,6 px dan mewarisi
//! warna teks (`currentColor`). Menyimpannya sebagai data jalur SVG membuat
//! bundel tetap kecil dan tidak menambah permintaan jaringan.

use leptos::prelude::*;

/// Ikon navigasi dasbor.
pub const DASBOR: &str = r#"<rect x="3" y="3" width="7.5" height="7.5" rx="1.6"/><rect x="13.5" y="3" width="7.5" height="7.5" rx="1.6"/><rect x="3" y="13.5" width="7.5" height="7.5" rx="1.6"/><rect x="13.5" y="13.5" width="7.5" height="7.5" rx="1.6"/>"#;

/// Ikon blok.
pub const BLOK: &str = r#"<path d="M12 2.8 20.5 7v10L12 21.2 3.5 17V7z"/><path d="M3.5 7 12 11.2 20.5 7"/><path d="M12 11.2V21.2"/>"#;

/// Ikon transaksi.
pub const TRANSAKSI: &str = r#"<path d="M4 8.5h13.5l-3.2-3.2"/><path d="M20 15.5H6.5l3.2 3.2"/>"#;

/// Ikon akun atau alamat.
pub const AKUN: &str =
    r#"<circle cx="12" cy="8" r="3.4"/><path d="M5 20c0-3.6 3.1-5.6 7-5.6s7 2 7 5.6"/>"#;

/// Ikon dompet.
pub const DOMPET: &str = r#"<rect x="3" y="6" width="18" height="13" rx="2.6"/><path d="M3 10.2h18"/><circle cx="16.4" cy="14.8" r="1.15"/>"#;

/// Ikon portal pengembang.
pub const PENGEMBANG: &str = r#"<path d="M9 7 4.5 12 9 17"/><path d="M15 7l4.5 5L15 17"/>"#;

/// Ikon jaringan.
pub const JARINGAN: &str = r#"<circle cx="12" cy="5" r="2.2"/><circle cx="5" cy="18" r="2.2"/><circle cx="19" cy="18" r="2.2"/><path d="M12 7.2v4.4"/><path d="M12 11.6 6.6 16.2"/><path d="M12 11.6l5.4 4.6"/>"#;

/// Ikon informasi.
pub const INFO: &str = r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5.2"/><circle cx="12" cy="7.8" r=".95" fill="currentColor" stroke="none"/>"#;

/// Ikon pencarian.
pub const CARI: &str = r#"<circle cx="11" cy="11" r="6.5"/><path d="m16.2 16.2 4 4"/>"#;

/// Ikon mode terang.
pub const MATAHARI: &str = r#"<circle cx="12" cy="12" r="4"/><path d="M12 2.2v2M12 19.8v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2.2 12h2M19.8 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>"#;

/// Ikon mode gelap.
pub const BULAN: &str = r#"<path d="M20.2 14.6A8.6 8.6 0 0 1 9.4 3.8a8.6 8.6 0 1 0 10.8 10.8z"/>"#;

/// Ikon menu.
pub const MENU: &str = r#"<path d="M4 7h16M4 12h16M4 17h16"/>"#;

/// Ikon tutup.
pub const TUTUP: &str = r#"<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>"#;

/// Ikon panah ke kiri.
pub const PANAH_KIRI: &str = r#"<path d="M19 12H5"/><path d="m11 6-6 6 6 6"/>"#;

/// Ikon panah ke kanan.
pub const PANAH_KANAN: &str = r#"<path d="M5 12h14"/><path d="m13 6 6 6-6 6"/>"#;

/// Ikon salin.
pub const SALIN: &str = r#"<rect x="9" y="9" width="11" height="11" rx="2.2"/><path d="M15 6.6A2.6 2.6 0 0 0 12.4 4H6.6A2.6 2.6 0 0 0 4 6.6v5.8A2.6 2.6 0 0 0 6.6 15"/>"#;

/// Ikon centang.
pub const PERIKSA: &str = r#"<path d="M5 12.5 9.6 17 19 7.5"/>"#;

/// Ikon penambangan.
pub const TAMBANG: &str =
    r#"<path d="M13.2 3.6 20.4 10.8l-2.6 2.6-7.2-7.2z"/><path d="M11.8 8.2 4 16l4 4 7.8-7.8"/>"#;

/// Ikon faucet.
pub const FAUCET: &str = r#"<path d="M12 3.4c3.3 3.7 5.6 6.4 5.6 9.3A5.6 5.6 0 0 1 12 18.3a5.6 5.6 0 0 1-5.6-5.6c0-2.9 2.3-5.6 5.6-9.3z"/>"#;

/// Ikon peringatan.
pub const PERINGATAN: &str = r#"<path d="M12 3.6 21 19.6H3z"/><path d="M12 9.4v4.6"/><circle cx="12" cy="16.9" r=".95" fill="currentColor" stroke="none"/>"#;

/// Ikon galat.
pub const GALAT: &str = r#"<circle cx="12" cy="12" r="9"/><path d="M12 7.4v5.4"/><circle cx="12" cy="16.2" r=".95" fill="currentColor" stroke="none"/>"#;

/// Ikon jam.
pub const JAM: &str = r#"<circle cx="12" cy="12" r="8.6"/><path d="M12 7v5.4l3.4 2"/>"#;

/// Ikon kunci.
pub const KUNCI: &str = r#"<rect x="4.5" y="10.4" width="15" height="9.6" rx="2.2"/><path d="M8 10.4V8a4 4 0 0 1 8 0v2.4"/>"#;

/// Ikon unduh.
pub const UNDUH: &str =
    r#"<path d="M12 4v10.4"/><path d="m7.4 10 4.6 4.6 4.6-4.6"/><path d="M4.6 19.2h14.8"/>"#;

/// Ikon tren naik.
pub const NAIK: &str = r#"<path d="m3.4 16.4 5.8-5.8 4 4 7.4-7.4"/><path d="M15.2 7.2h5.4v5.4"/>"#;

/// Ikon tren turun.
pub const TURUN: &str =
    r#"<path d="m3.4 7.6 5.8 5.8 4-4 7.4 7.4"/><path d="M15.2 16.8h5.4v-5.4"/>"#;

/// Ikon sambungan.
pub const SAMBUNGAN: &str = r#"<path d="M9.6 14.4 14.4 9.6"/><path d="M8 12 5.9 14.1a3.5 3.5 0 0 0 4.9 4.9L13 17"/><path d="M16 12l2.1-2.1a3.5 3.5 0 0 0-4.9-4.9L11 7"/>"#;

/// Ikon dokumentasi.
pub const BUKU: &str = r#"<path d="M4 5.6A1.6 1.6 0 0 1 5.6 4H11v16H5.6A1.6 1.6 0 0 1 4 18.4z"/><path d="M20 5.6A1.6 1.6 0 0 0 18.4 4H13v16h5.4A1.6 1.6 0 0 0 20 18.4z"/>"#;

/// Ikon terminal.
pub const TERMINAL: &str = r#"<rect x="3" y="4.6" width="18" height="14.8" rx="2.6"/><path d="m7.2 10 2.6 2.6-2.6 2.6"/><path d="M12.6 15.2h4.2"/>"#;

/// Ikon bantuan.
pub const BANTUAN: &str = r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.6 2.6 0 1 1 3.5 2.5c-.7.3-1 .9-1 1.7"/><circle cx="12" cy="16.5" r=".95" fill="currentColor" stroke="none"/>"#;

/// Ikon muat ulang.
pub const MUAT_ULANG: &str =
    r#"<path d="M20 11.4A8.2 8.2 0 1 0 18.4 17"/><path d="M20 5.4v6h-6"/>"#;

/// Ikon lapisan rantai.
pub const LAPISAN: &str =
    r#"<path d="M12 3 4 7l8 4 8-4z"/><path d="m4 12 8 4 8-4"/><path d="m4 17 8 4 8-4"/>"#;

/// Ikon kosong (kotak terbuka).
pub const KOSONG: &str = r#"<path d="M4 8.4 12 4l8 4.4v7.2L12 20l-8-4.4z"/><path d="M8.4 6.2 16 10.4"/><path d="M12 11.6V20"/>"#;

/// Menampilkan satu ikon garis.
#[component]
pub fn Ikon(
    /// Data jalur SVG di dalam kanvas 24×24.
    #[prop(into)]
    jalur: String,
    /// Ukuran sisi ikon dalam piksel.
    #[prop(optional)]
    ukuran: Option<u32>,
) -> impl IntoView {
    let sisi = ukuran.unwrap_or(18).to_string();

    view! {
        <svg
            viewBox="0 0 24 24"
            width=sisi.clone()
            height=sisi
            fill="none"
            stroke="currentColor"
            stroke-width="1.6"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            focusable="false"
            inner_html=jalur
        ></svg>
    }
}
