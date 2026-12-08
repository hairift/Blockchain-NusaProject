//! Akar aplikasi: penyedia konteks dan peta rute.

use leptos::prelude::*;
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::path;

use crate::dom;
use crate::halaman;
use crate::komponen::tata_letak::TataLetak;
use crate::komponen::toast;
use crate::realtime;

/// Aplikasi NusaChain.
#[component]
pub fn Aplikasi() -> impl IntoView {
    let tema = RwSignal::new(dom::tema_tersimpan());
    provide_context(tema);

    // Terapkan tema setiap kali berubah, termasuk saat pengguna menekan tombol.
    Effect::new(move |_| {
        let tema = tema.get();
        dom::terapkan_tema(&tema);
    });

    toast::sediakan_toast();
    realtime::mulai();

    view! {
        <Router>
            <Routes fallback=|| view! { <halaman::tidak_ditemukan::HalamanTidakDitemukan /> }>
                <ParentRoute path=path!("/") view=TataLetak>
                    <Route path=path!("") view=halaman::dasbor::HalamanDasbor />
                    <Route path=path!("blok") view=halaman::blok::HalamanBlok />
                    <Route path=path!("blok/:tinggi") view=halaman::detail_blok::HalamanDetailBlok />
                    <Route path=path!("transaksi") view=halaman::transaksi::HalamanTransaksi />
                    <Route
                        path=path!("transaksi/:hash")
                        view=halaman::detail_transaksi::HalamanDetailTransaksi
                    />
                    <Route path=path!("akun/:alamat") view=halaman::alamat::HalamanAlamat />
                    <Route path=path!("dompet") view=halaman::dompet::HalamanDompet />
                    <Route path=path!("pengembang") view=halaman::pengembang::HalamanPengembang />
                    <Route path=path!("jaringan") view=halaman::jaringan::HalamanJaringan />
                    <Route path=path!("tentang") view=halaman::tentang::HalamanTentang />
                    <Route path=path!("/*") view=halaman::tidak_ditemukan::HalamanTidakDitemukan />
                </ParentRoute>
            </Routes>
        </Router>
    }
}
