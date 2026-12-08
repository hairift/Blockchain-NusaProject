//! Layanan penambangan asinkron.
//!
//! Proof-of-Work memakan CPU dan waktu. Bila dijalankan langsung di dalam task
//! async, seluruh runtime Tokio akan berhenti melayani permintaan lain. Karena
//! itu proses tambang dipindahkan ke `spawn_blocking` dan node hanya memegang
//! kunci baca saat menyusun pekerjaan serta kunci tulis saat mengkomit hasilnya.
//!
//! Penambangan juga dapat dibatalkan: [`RuntimeNode::batalkan_penambangan`]
//! mengeset sinyal yang diperiksa berkala oleh mesin konsensus.

use std::sync::atomic::Ordering;

use nusachain_core::blok::Blok;
use nusachain_core::konsensus::MesinKonsensus;

use crate::galat::GalatNode;
use crate::runtime::StatusBersama;
use crate::waktu_unix_sekarang;

/// Menambang tepat satu blok.
///
/// # Parameter
///
/// * `node` — status bersama node.
/// * `alamat_penambang` — alamat penerima hadiah. Bila `None`, dipakai alamat
///   penambang otomatis dari konfigurasi.
///
/// # Galat
///
/// * [`GalatNode::SedangMenambang`] bila sudah ada proses tambang berjalan.
/// * [`GalatNode::PenambanganDibatalkan`] bila permintaan batal diterima.
/// * Galat domain bila blok hasil tambang tidak lagi valid (misalnya karena ada
///   blok lain yang lebih dulu masuk).
pub async fn tambang_sekali(
    node: StatusBersama,
    alamat_penambang: Option<String>,
) -> Result<Blok, GalatNode> {
    // 1. Klaim hak menambang dan susun pekerjaan di bawah kunci baca.
    let (pembatal, pekerjaan) = {
        let node_baca = node.read().await;

        if !node_baca.mulai_menambang() {
            return Err(GalatNode::SedangMenambang);
        }

        let pembatal = node_baca.pembatal_tambang();

        let pekerjaan = match node_baca.siapkan_pekerjaan_tambang(alamat_penambang.as_deref()) {
            Ok(pekerjaan) => pekerjaan,
            Err(galat) => {
                node_baca.selesai_menambang();
                return Err(galat);
            }
        };

        (pembatal, pekerjaan)
    };

    // 2. Jalankan Proof-of-Work di luar kunci.
    let hasil = tokio::task::spawn_blocking(move || {
        MesinKonsensus::tambang_blok(
            pekerjaan.indeks,
            pekerjaan.hash_sebelumnya.clone(),
            pekerjaan.daftar_transaksi.clone(),
            pekerjaan.tingkat_kesulitan,
            pekerjaan.waktu_dibuat,
            &pembatal,
        )
    })
    .await
    .map_err(|galat| {
        GalatNode::PermintaanTidakValid(format!("task penambangan gagal dijalankan: {galat}"))
    })?;

    let blok = match hasil {
        Some(blok) => blok,
        None => {
            let node_baca = node.read().await;
            node_baca.selesai_menambang();
            return Err(GalatNode::PenambanganDibatalkan);
        }
    };

    // 3. Komit di bawah kunci tulis.
    let mut node_tulis = node.write().await;
    let hasil_komit = node_tulis.komit_blok(blok);
    node_tulis.selesai_menambang();
    hasil_komit
}

/// Menjalankan penambang otomatis di latar belakang.
///
/// Blok baru ditambang ketika ada transaksi menunggu, atau ketika rantai sudah
/// diam lebih lama dari dua kali target waktu blok. Dengan begitu rantai tetap
/// hidup tanpa membanjiri CPU saat tidak ada aktivitas.
pub fn jalankan_penambang_otomatis(node: StatusBersama) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let (interval, perlu_tambang) = {
                let node_baca = node.read().await;
                let interval = node_baca.konfigurasi().interval_penambang_detik.max(1);

                let perlu = if !node_baca.penambangan_otomatis()
                    || node_baca.sedang_menambang()
                    || node_baca.konfigurasi().alamat_penambang_otomatis.is_none()
                {
                    false
                } else {
                    let ada_antrean = !node_baca.mempool().kosong();
                    let diam = match node_baca.rantai().blok_terakhir() {
                        Ok(blok) => {
                            waktu_unix_sekarang() - blok.waktu_dibuat >= (interval as i64) * 2
                        }
                        Err(_) => true,
                    };
                    ada_antrean || diam
                };

                (interval, perlu)
            };

            if perlu_tambang {
                if let Err(galat) = tambang_sekali(node.clone(), None).await {
                    tracing::debug!(?galat, "penambangan otomatis dilewati");
                }
            }

            tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
        }
    })
}

/// Memeriksa apakah penambangan otomatis sedang aktif.
pub async fn otomatis_aktif(node: &StatusBersama) -> bool {
    node.read().await.penambangan_otomatis()
}

/// Mematikan penambangan otomatis dan membatalkan proses yang sedang berjalan.
pub async fn hentikan_penambangan(node: &StatusBersama) {
    let node_baca = node.read().await;
    node_baca.batalkan_penambangan();
    node_baca.penanda_otomatis().store(false, Ordering::Relaxed);
}
