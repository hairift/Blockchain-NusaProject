//! Titik masuk antarmuka NusaChain.
//!
//! Aplikasi ini berjalan sepenuhnya di peramban sebagai WebAssembly. Ia
//! berbicara dengan node melalui API HTTP dan WebSocket pada asal yang sama,
//! sehingga tidak memerlukan konfigurasi alamat tambahan.

mod api;
mod app;
mod dom;
mod format;
mod halaman;
mod komponen;
mod model;
mod realtime;

/// Memasang aplikasi ke elemen akar.
fn main() {
    use wasm_bindgen::JsCast;

    console_error_panic_hook::set_once();

    let Some(akar) = web_sys::window()
        .and_then(|jendela| jendela.document())
        .and_then(|dokumen| dokumen.get_element_by_id("akar"))
        .and_then(|elemen| elemen.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };

    // Aplikasi dipasang sekali dan dibiarkan hidup selama halaman terbuka.
    leptos::mount::mount_to(akar, app::Aplikasi).forget();
}
