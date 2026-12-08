//! Klien realtime berbasis WebSocket.
//!
//! Node menerbitkan peristiwa setiap kali ada blok baru, transaksi masuk, atau
//! perubahan status penambangan. Klien ini menyimpan hasilnya pada sinyal
//! global sehingga halaman cukup membaca sinyal tersebut sebagai dependensi
//! untuk memuat ulang datanya.
//!
//! Bila koneksi terputus, klien mencoba menyambung ulang dengan jeda yang
//! bertambah, dan selama terputus antarmuka tetap diperbarui lewat penyegaran
//! berkala agar tidak terasa beku.

use std::cell::RefCell;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{MessageEvent, WebSocket};

use crate::dom;
use crate::format;

/// Jeda dasar sebelum mencoba menyambung ulang, dalam milidetik.
const JEDA_SAMBUNG_ULANG_MS: u32 = 3_000;

/// Batas percobaan sambung ulang sebelum jeda berhenti bertambah.
const BATAS_PERCOBAAN: u32 = 5;

/// Jeda penyegaran berkala saat koneksi realtime tidak tersedia.
const JEDA_PENYEGARAN_MS: u32 = 20_000;

/// Jumlah peristiwa yang disimpan untuk umpan aktivitas.
const BATAS_UMPAN: usize = 12;

/// Callback pesan WebSocket yang harus tetap hidup selama halaman terbuka.
type PenjagaPesan = RefCell<Vec<Closure<dyn FnMut(MessageEvent)>>>;

/// Callback status koneksi (buka, tutup, galat).
type PenjagaStatus = RefCell<Vec<Closure<dyn FnMut(web_sys::Event)>>>;

thread_local! {
    /// Penjaga agar callback JavaScript tidak dibersihkan sebelum waktunya.
    static PENJAGA: PenjagaPesan = RefCell::new(Vec::new());
    static PENJAGA_STATUS: PenjagaStatus = RefCell::new(Vec::new());
}

/// Satu peristiwa ringkas untuk umpan aktivitas di dasbor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeristiwaRingkas {
    /// Judul singkat, misalnya `Blok #12 ditambahkan`.
    pub judul: String,
    /// Keterangan tambahan.
    pub detail: String,
    /// Waktu penerimaan, dalam detik Unix.
    pub waktu: i64,
    /// Jenis peristiwa menurut node.
    pub jenis: String,
}

/// Status realtime yang dibagikan ke seluruh halaman.
#[derive(Debug, Clone, Copy)]
pub struct Realtime {
    /// `true` bila soket sedang terbuka.
    pub terhubung: RwSignal<bool>,
    /// Nomor versi data; bertambah setiap ada perubahan.
    pub versi: RwSignal<u64>,
    /// Ketinggian rantai terakhir yang diketahui.
    pub tinggi: RwSignal<u64>,
    /// Jumlah transaksi menunggu.
    pub tertunda: RwSignal<usize>,
    /// `true` bila node sedang menambang.
    pub sedang_menambang: RwSignal<bool>,
    /// Umpan peristiwa terbaru, terbaru lebih dulu.
    pub peristiwa: RwSignal<Vec<PeristiwaRingkas>>,
}

impl Realtime {
    /// Menandai data berubah sehingga seluruh halaman memuat ulang.
    fn tandai_berubah(&self) {
        self.versi.update(|versi| *versi = versi.wrapping_add(1));
    }

    /// Menambahkan peristiwa ke umpan aktivitas.
    fn catat(&self, jenis: &str, judul: String, detail: String) {
        let baru = PeristiwaRingkas {
            judul,
            detail,
            waktu: dom::sekarang_unix(),
            jenis: jenis.to_string(),
        };

        self.peristiwa.update(|daftar| {
            daftar.insert(0, baru);
            daftar.truncate(BATAS_UMPAN);
        });
    }
}

/// Membuat status realtime, mendaftarkannya ke konteks, lalu menyambung.
pub fn mulai() -> Realtime {
    let realtime = Realtime {
        terhubung: RwSignal::new(false),
        versi: RwSignal::new(0),
        tinggi: RwSignal::new(0),
        tertunda: RwSignal::new(0),
        sedang_menambang: RwSignal::new(false),
        peristiwa: RwSignal::new(Vec::new()),
    };

    provide_context(realtime);
    sambungkan(realtime, 0);
    mulai_penyegar(realtime);

    realtime
}

/// Menyambungkan soket dan memasang penangan peristiwa.
fn sambungkan(realtime: Realtime, percobaan: u32) {
    let Some(alamat) = dom::alamat_websocket() else {
        return;
    };

    let Ok(soket) = WebSocket::new(&alamat) else {
        jadwalkan_sambung_ulang(realtime, percobaan);
        return;
    };

    let saat_pesan = Closure::<dyn FnMut(MessageEvent)>::new(move |pesan: MessageEvent| {
        let Some(teks) = pesan.data().as_string() else {
            return;
        };
        tangani_pesan(realtime, &teks);
    });

    let saat_buka = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        realtime.terhubung.set(true);
        realtime.tandai_berubah();
    });

    let saat_tutup = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        realtime.terhubung.set(false);
        jadwalkan_sambung_ulang(realtime, percobaan);
    });

    soket.set_onmessage(Some(saat_pesan.as_ref().unchecked_ref()));
    soket.set_onopen(Some(saat_buka.as_ref().unchecked_ref()));
    soket.set_onclose(Some(saat_tutup.as_ref().unchecked_ref()));
    soket.set_onerror(Some(saat_tutup.as_ref().unchecked_ref()));

    PENJAGA.with(|penjaga| {
        let mut penjaga = penjaga.borrow_mut();
        penjaga.push(saat_pesan);
        if penjaga.len() > 4 {
            penjaga.remove(0);
        }
    });
    PENJAGA_STATUS.with(|penjaga| {
        let mut penjaga = penjaga.borrow_mut();
        penjaga.push(saat_buka);
        penjaga.push(saat_tutup);
        if penjaga.len() > 8 {
            penjaga.remove(0);
            penjaga.remove(0);
        }
    });

    // Soket harus tetap hidup selama halaman terbuka.
    std::mem::forget(soket);
}

/// Menjadwalkan percobaan sambung ulang dengan jeda yang bertambah.
fn jadwalkan_sambung_ulang(realtime: Realtime, percobaan: u32) {
    if percobaan >= BATAS_PERCOBAAN * 2 {
        return;
    }

    let jeda = JEDA_SAMBUNG_ULANG_MS * (percobaan.min(BATAS_PERCOBAAN) + 1);

    gloo_timers::callback::Timeout::new(jeda, move || {
        if !realtime.terhubung.get_untracked() {
            sambungkan(realtime, percobaan + 1);
        }
    })
    .forget();
}

/// Menyegarkan data secara berkala saat realtime tidak tersedia.
fn mulai_penyegar(realtime: Realtime) {
    leptos::task::spawn_local(async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(JEDA_PENYEGARAN_MS).await;
            if !realtime.terhubung.get_untracked() {
                realtime.tandai_berubah();
            }
        }
    });
}

/// Menerjemahkan pesan JSON dari node menjadi perubahan sinyal.
fn tangani_pesan(realtime: Realtime, teks: &str) {
    let Ok(nilai) = serde_json::from_str::<serde_json::Value>(teks) else {
        return;
    };

    let jenis = nilai.get("jenis").and_then(|n| n.as_str()).unwrap_or("");

    match jenis {
        "terhubung" => {
            realtime.terhubung.set(true);
            if let Some(tinggi) = nilai.get("tinggi").and_then(|n| n.as_u64()) {
                realtime.tinggi.set(tinggi);
            }
            if let Some(tertunda) = nilai.get("transaksi_tertunda").and_then(|n| n.as_u64()) {
                realtime.tertunda.set(tertunda as usize);
            }
            realtime.tandai_berubah();
        }
        "blok_baru" => {
            let blok = nilai.get("blok");
            let indeks = blok
                .and_then(|b| b.get("indeks"))
                .and_then(|n| n.as_u64())
                .unwrap_or(0);
            let jumlah_transaksi = blok
                .and_then(|b| b.get("daftar_transaksi"))
                .and_then(|d| d.as_array())
                .map(|d| d.len())
                .unwrap_or(0);

            realtime.tinggi.set(indeks);
            realtime.tandai_berubah();
            realtime.catat(
                jenis,
                format!("Blok #{} ditambahkan", format::angka(indeks)),
                format!("{} transaksi terkonfirmasi", jumlah_transaksi),
            );
        }
        "transaksi_baru" => {
            realtime.tandai_berubah();
            realtime.catat(
                jenis,
                "Transaksi baru masuk mempool".to_string(),
                "Menunggu untuk dimasukkan ke blok berikutnya".to_string(),
            );
        }
        "transaksi_terkonfirmasi" => {
            let hash = nilai
                .get("hash")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_string();
            let blok = nilai.get("blok").and_then(|n| n.as_u64()).unwrap_or(0);
            realtime.tandai_berubah();
            realtime.catat(
                jenis,
                "Transaksi terkonfirmasi".to_string(),
                format!("Masuk blok #{} · {}", blok, format::hash_pendek(&hash)),
            );
        }
        "status_penambangan" => {
            let menambang = nilai
                .get("sedang_menambang")
                .and_then(|n| n.as_bool())
                .unwrap_or(false);
            realtime.sedang_menambang.set(menambang);
            realtime.tandai_berubah();
        }
        "statistik_jaringan" => {
            if let Some(tinggi) = nilai.get("tinggi").and_then(|n| n.as_u64()) {
                realtime.tinggi.set(tinggi);
            }
            if let Some(tertunda) = nilai.get("transaksi_tertunda").and_then(|n| n.as_u64()) {
                realtime.tertunda.set(tertunda as usize);
            }
            realtime.tandai_berubah();
        }
        "tertinggal" => {
            // Klien tertinggal: paksa muat ulang agar kembali sinkron.
            realtime.tandai_berubah();
        }
        _ => {}
    }
}
