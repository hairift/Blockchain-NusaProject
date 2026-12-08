//! Notifikasi ringkas (toast) yang muncul di sudut layar.
//!
//! Notifikasi dipakai untuk mengonfirmasi aksi tulis: transaksi terkirim, klaim
//! faucet berhasil, atau galat yang perlu diketahui pengguna. Setiap notifikasi
//! hilang sendiri setelah beberapa detik agar tidak menutupi antarmuka.

use leptos::prelude::*;

use crate::komponen::ikon::{self, Ikon};

/// Lama tampil notifikasi sebelum hilang sendiri.
const UMUR_TOAST_MS: u32 = 4_500;

/// Varian notifikasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JenisToast {
    /// Aksi berhasil.
    Sukses,
    /// Aksi gagal.
    Galat,
    /// Informasi netral.
    Info,
}

impl JenisToast {
    /// Kelas CSS untuk varian ini.
    fn kelas(self) -> &'static str {
        match self {
            Self::Sukses => "sukses",
            Self::Galat => "galat",
            Self::Info => "info",
        }
    }

    /// Data jalur ikon untuk varian ini.
    fn jalur_ikon(self) -> &'static str {
        match self {
            Self::Sukses => ikon::PERIKSA,
            Self::Galat => ikon::GALAT,
            Self::Info => ikon::INFO,
        }
    }
}

/// Satu notifikasi aktif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PesanToast {
    /// Nomor unik untuk keperluan animasi dan penutupan.
    pub id: u32,
    /// Varian notifikasi.
    pub jenis: JenisToast,
    /// Teks yang ditampilkan.
    pub pesan: String,
}

/// Penyimpan notifikasi yang dibagikan lewat konteks.
#[derive(Debug, Clone, Copy)]
pub struct ToastStore {
    daftar: RwSignal<Vec<PesanToast>>,
    urutan: RwSignal<u32>,
}

impl ToastStore {
    /// Membuat penyimpan baru.
    fn baru() -> Self {
        Self {
            daftar: RwSignal::new(Vec::new()),
            urutan: RwSignal::new(0),
        }
    }

    /// Menampilkan notifikasi baru.
    pub fn tampilkan(&self, jenis: JenisToast, pesan: impl Into<String>) {
        let id = self.urutan.get_untracked() + 1;
        self.urutan.set(id);

        let baru = PesanToast {
            id,
            jenis,
            pesan: pesan.into(),
        };

        self.daftar.update(|daftar| {
            daftar.push(baru);
            // Batasi jumlah agar antrean tidak menutupi layar.
            if daftar.len() > 4 {
                daftar.remove(0);
            }
        });

        let daftar = self.daftar;
        gloo_timers::callback::Timeout::new(UMUR_TOAST_MS, move || {
            daftar.update(|daftar| daftar.retain(|toast| toast.id != id));
        })
        .forget();
    }

    /// Notifikasi keberhasilan.
    pub fn sukses(&self, pesan: impl Into<String>) {
        self.tampilkan(JenisToast::Sukses, pesan);
    }

    /// Notifikasi kegagalan.
    pub fn galat(&self, pesan: impl Into<String>) {
        self.tampilkan(JenisToast::Galat, pesan);
    }

    /// Notifikasi informasi.
    pub fn info(&self, pesan: impl Into<String>) {
        self.tampilkan(JenisToast::Info, pesan);
    }

    /// Menutup satu notifikasi berdasarkan nomor uniknya.
    pub fn tutup(&self, id: u32) {
        self.daftar
            .update(|daftar| daftar.retain(|toast| toast.id != id));
    }
}

/// Membuat penyimpan notifikasi dan mendaftarkannya ke konteks.
pub fn sediakan_toast() -> ToastStore {
    let toko = ToastStore::baru();
    provide_context(toko);
    toko
}

/// Mengambil penyimpan notifikasi dari konteks.
///
/// # Panics
///
/// Bila dipanggil di luar [`sediakan_toast`].
pub fn pakai_toast() -> ToastStore {
    use_context::<ToastStore>().expect("ToastStore belum disediakan pada konteks")
}

/// Mengambil penyimpan notifikasi bila tersedia.
pub fn pakai_toast_opsional() -> Option<ToastStore> {
    use_context::<ToastStore>()
}

/// Menampilkan seluruh notifikasi aktif.
#[component]
pub fn WadhahToast() -> impl IntoView {
    let Some(toko) = pakai_toast_opsional() else {
        return view! { <div></div> }.into_any();
    };

    let daftar = toko.daftar;

    view! {
        <div class="toast-wadah" role="status" aria-live="polite">
            {move || {
                daftar
                    .get()
                    .into_iter()
                    .map(|toast| {
                        let kelas = format!("toast {}", toast.jenis.kelas());
                        let jalur = toast.jenis.jalur_ikon();
                        let id = toast.id;
                        view! {
                            <div class=kelas>
                                <div class="toast-ikon">
                                    <Ikon jalur=jalur ukuran=16 />
                                </div>
                                <div class="toast-pesan">{toast.pesan}</div>
                                <button
                                    type="button"
                                    class="toast-tutup"
                                    aria-label="Tutup notifikasi"
                                    on:click=move |_| toko.tutup(id)
                                >
                                    <Ikon jalur=ikon::TUTUP ukuran=13 />
                                </button>
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
    .into_any()
}
