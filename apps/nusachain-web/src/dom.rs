//! Pembantu akses DOM dan penyimpanan peramban.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::window;

/// Kunci penyimpanan lokal untuk tema.
pub const KUNCI_TEMA: &str = "nusachain-tema";
/// Kunci penyimpanan lokal untuk dompet.
pub const KUNCI_DOMPET: &str = "nusachain-dompet";
/// Mengambil objek `document`.
pub fn dokumen() -> Option<web_sys::Document> {
    window()?.document()
}

/// Menyimpan nilai pada penyimpanan lokal.
pub fn simpan_lokal(kunci: &str, nilai: &str) {
    if let Some(penyimpanan) = penyimpanan_lokal() {
        let _ = penyimpanan.set_item(kunci, nilai);
    }
}

/// Membaca nilai dari penyimpanan lokal.
pub fn muat_lokal(kunci: &str) -> Option<String> {
    penyimpanan_lokal()?.get_item(kunci).ok().flatten()
}

/// Menghapus nilai dari penyimpanan lokal.
pub fn hapus_lokal(kunci: &str) {
    if let Some(penyimpanan) = penyimpanan_lokal() {
        let _ = penyimpanan.remove_item(kunci);
    }
}

fn penyimpanan_lokal() -> Option<web_sys::Storage> {
    window()?.local_storage().ok().flatten()
}

/// Menyalin teks ke papan klip.
///
/// Memakai Clipboard API peramban yang memerlukan konteks aman (`https` atau
/// `localhost`). Bila peramban menolak, fungsi mengembalikan `false` agar
/// pemanggil dapat menampilkan pesan yang jujur kepada pengguna.
pub async fn salin_ke_papan(teks: &str) -> bool {
    let Some(klip) = window().map(|win| win.navigator().clipboard()) else {
        return false;
    };

    let janji = klip.write_text(teks);
    JsFuture::from(janji).await.is_ok()
}

/// Menggulir ke atas halaman.
pub fn gulir_ke_atas() {
    if let Some(win) = window() {
        win.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

/// Stempel waktu Unix saat ini, dalam detik.
pub fn sekarang_unix() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

/// Memuat ulang halaman dari server.
pub fn muat_ulang_halaman() {
    if let Some(win) = window() {
        let _ = win.location().reload();
    }
}

/// Membaca parameter tema yang tersimpan, dengan `gelap` sebagai bawaan.
pub fn tema_tersimpan() -> String {
    match muat_lokal(KUNCI_TEMA).as_deref() {
        Some("terang") => "terang".to_string(),
        _ => "gelap".to_string(),
    }
}

/// Menerapkan tema ke elemen akar dokumen.
pub fn terapkan_tema(tema: &str) {
    if let Some(doc) = dokumen() {
        if let Some(akar) = doc.document_element() {
            let _ = akar.set_attribute("data-tema", tema);
        }
    }
}

/// Fokuskan elemen berdasarkan `id`-nya.
pub fn fokus_elemen(id: &str) {
    if let Some(doc) = dokumen() {
        if let Some(elemen) = doc.get_element_by_id(id) {
            if let Some(masukan) = elemen.dyn_ref::<web_sys::HtmlInputElement>() {
                let _ = masukan.focus();
            }
        }
    }
}

/// Alamat WebSocket untuk langganan peristiwa realtime.
pub fn alamat_websocket() -> Option<String> {
    let lokasi = window()?.location();
    let protokol = match lokasi.protocol().ok()?.as_str() {
        "https:" => "wss",
        _ => "ws",
    };
    let host = lokasi.host().ok()?;
    Some(format!("{protokol}://{host}/api/v1/ws"))
}
