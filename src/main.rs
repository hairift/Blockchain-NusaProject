//! Titik masuk node NusaChain.
//!
//! Menjalankan satu node lengkap: penyimpanan persisten, runtime konsensus,
//! REST API, WebSocket realtime, dan antarmuka web.
//!
//! # Penggunaan
//!
//! ```text
//! nusachain [OPSI]
//!
//! OPSI
//!   -p, --port <PORT>         Port HTTP (menimpa NUSACHAIN_PORT)
//!       --reset               Hapus seluruh data rantai sebelum mulai
//!       --bangun-ulang-indeks Bangun ulang indeks turunan dari blok otoritatif
//!       --tanpa-penambang     Jangan jalankan penambang otomatis
//!   -h, --help                Tampilkan bantuan
//! ```

use std::net::SocketAddr;
use std::sync::Arc;

use tokio::sync::RwLock;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use nusachain_api::bangun_router;
use nusachain_core::dompet::Dompet;
use nusachain_node::runtime::{RuntimeNode, StatusBersama};
use nusachain_node::{penambang, KonfigurasiNode};

/// Opsi baris perintah yang sudah diurai.
#[derive(Debug, Default)]
struct OpsiCli {
    port: Option<u16>,
    reset: bool,
    bangun_ulang_indeks: bool,
    tanpa_penambang: bool,
    bantuan: bool,
}

fn main() {
    let opsi = urai_argumen();

    if opsi.bantuan {
        cetak_bantuan();
        return;
    }

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(galat) => {
            eprintln!("Gagal membuat runtime Tokio: {galat}");
            std::process::exit(1);
        }
    };

    if let Err(galat) = runtime.block_on(jalankan(opsi)) {
        eprintln!("\n  Node berhenti: {galat}\n");
        std::process::exit(1);
    }
}

async fn jalankan(opsi: OpsiCli) -> Result<(), String> {
    siapkan_logging();

    let mut konfigurasi = KonfigurasiNode::dari_env();
    if let Some(port) = opsi.port {
        konfigurasi.port = port;
    }
    if opsi.tanpa_penambang {
        konfigurasi.penambangan_otomatis = false;
    }

    cetak_sampul(&konfigurasi);

    // 1. Reset data bila diminta.
    if opsi.reset {
        hapus_data(&konfigurasi)?;
        println!("  Data lama dihapus: {}", konfigurasi.jalur_data.display());
    }

    // 2. Siapkan alamat penambang pengembangan bila tidak dikonfigurasi.
    if konfigurasi.alamat_penambang_otomatis.is_none() && konfigurasi.penambangan_otomatis {
        let dompet = muat_atau_buat_penambang_dev(&konfigurasi)?;
        println!(
            "  Penambang otomatis aktif dengan alamat {}",
            dompet.alamat_hex()
        );
        konfigurasi.alamat_penambang_otomatis = Some(dompet.alamat_hex());
    }

    // 3. Buka node (memuat rantai dari penyimpanan atau membuat genesis).
    let node = RuntimeNode::baru(konfigurasi.clone()).map_err(|e| e.to_string())?;

    if opsi.bangun_ulang_indeks {
        println!("  Membangun ulang indeks turunan...");
        node.penyimpanan()
            .bangun_ulang_indeks(node.rantai())
            .map_err(|e| format!("gagal membangun ulang indeks: {e}"))?;
        println!("  Indeks selesai dibangun ulang.");
    }

    let ringkasan = node.ringkasan();
    println!(
        "  Rantai dimuat: {} blok, {} transaksi, {} akun",
        ringkasan.jumlah_blok, ringkasan.jumlah_transaksi, ringkasan.jumlah_akun
    );
    println!(
        "  Pucuk rantai: #{} {}",
        ringkasan.tinggi,
        potong(&ringkasan.hash_pucuk, 20)
    );

    let status: StatusBersama = Arc::new(RwLock::new(node));

    // 4. Jalankan penambang otomatis bila diaktifkan.
    if konfigurasi.penambangan_otomatis {
        penambang::jalankan_penambang_otomatis(status.clone());
    }

    // 5. Bangun server HTTP.
    let alamat = konfigurasi.alamat_socket()?;
    let pendengar = bind_dengan_fallback(&konfigurasi, &alamat).await?;
    let alamat_aktual = pendengar
        .local_addr()
        .map_err(|e| format!("gagal membaca alamat lokal: {e}"))?;

    let aplikasi = bangun_router(
        status.clone(),
        konfigurasi.direktori_web.clone(),
        konfigurasi.batas_permintaan_per_menit,
    );

    let ada_web = konfigurasi.direktori_web.join("index.html").is_file();
    let garis = "  ".to_string() + &"-".repeat(58);

    println!();
    println!("{garis}");
    if ada_web {
        println!("  Explorer      http://{alamat_aktual}/");
    } else {
        println!("  Explorer      belum dibangun - buka http://{alamat_aktual}/ untuk panduan");
    }
    println!("  REST API      http://{alamat_aktual}/api/v1");
    println!("  OpenAPI       http://{alamat_aktual}/api/v1/openapi.json");
    println!("  WebSocket     ws://{alamat_aktual}/api/v1/ws");
    println!("{garis}");
    println!("  Tekan Ctrl+C untuk berhenti.\n");

    tracing::info!(alamat = %alamat_aktual, "node NusaChain aktif");

    axum::serve(
        pendengar,
        aplikasi.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(sinyal_berhenti())
    .await
    .map_err(|e| format!("server HTTP gagal berjalan: {e}"))?;

    println!(
        "\n  Node dihentikan dengan rapi. Data tersimpan di {}",
        konfigurasi.jalur_data.display()
    );

    // Hentikan penambang agar tidak ada penulisan setelah shutdown.
    penambang::hentikan_penambangan(&status).await;

    Ok(())
}

/// Mengurai argumen baris perintah.
fn urai_argumen() -> OpsiCli {
    let mut opsi = OpsiCli::default();
    let argumen: Vec<String> = std::env::args().skip(1).collect();
    let mut indeks = 0;

    while indeks < argumen.len() {
        let arg = argumen[indeks].as_str();

        match arg {
            "--port" | "-p" => {
                if let Some(nilai) = argumen.get(indeks + 1) {
                    opsi.port = nilai.parse().ok();
                    indeks += 1;
                }
            }
            "--reset" => opsi.reset = true,
            "--bangun-ulang-indeks" => opsi.bangun_ulang_indeks = true,
            "--tanpa-penambang" => opsi.tanpa_penambang = true,
            "--bantuan" | "-h" | "--help" => opsi.bantuan = true,
            lain => {
                // Argumen berupa angka dianggap port, seperti perilaku versi lama.
                if let Ok(port) = lain.parse::<u16>() {
                    opsi.port = Some(port);
                }
            }
        }

        indeks += 1;
    }

    opsi
}

fn cetak_bantuan() {
    println!("NusaChain - node blockchain edukatif berbasis Rust\n");
    println!("Penggunaan: nusachain [OPSI]\n");
    println!("OPSI");
    println!("  -p, --port <PORT>        Port HTTP (bawaan 3000)");
    println!("      --reset              Hapus seluruh data rantai sebelum mulai");
    println!("      --bangun-ulang-indeks Bangun ulang indeks turunan dari blok otoritatif");
    println!("      --tanpa-penambang    Jangan jalankan penambang otomatis");
    println!("  -h, --help               Tampilkan bantuan ini\n");
    println!("VARIABEL LINGKUNGAN");
    println!("  NUSACHAIN_DATA           Jalur basis data (bawaan data/nusachain.redb)");
    println!("  NUSACHAIN_PORT           Port HTTP");
    println!("  NUSACHAIN_BIND           Alamat bind (bawaan 127.0.0.1)");
    println!("  NUSACHAIN_JARINGAN       Nama jaringan (bawaan localnet)");
    println!("  NUSACHAIN_AUTO_MINING    true/false (bawaan true)");
    println!("  NUSACHAIN_MINER          Alamat penerima hadiah penambang otomatis");
    println!("  NUSACHAIN_FAUCET         true/false (bawaan true)");
    println!("  NUSACHAIN_WEB_DIST       Direktori hasil build Leptos");
    println!("  RUST_LOG                 Tingkat log, misalnya info atau debug");
}

fn siapkan_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        "nusachain=info,nusachain_api=info,nusachain_node=info,axum=warn".into()
    });

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .init();
}

fn cetak_sampul(konfigurasi: &KonfigurasiNode) {
    println!();
    println!("   N U S A C H A I N");
    println!("   Node blockchain edukatif - Rust + Axum + Leptos");
    println!(
        "   Jaringan: {} | Data: {}",
        konfigurasi.id_jaringan,
        konfigurasi.jalur_data.display()
    );
    println!();
}

/// Memuat kunci penambang pengembangan, atau membuatnya sekali bila belum ada.
///
/// Kunci ini hanya untuk localnet: disimpan di direktori data yang tidak masuk
/// ke Git. Pada jaringan nyata, alamat penambang harus dikelola pengguna.
fn muat_atau_buat_penambang_dev(konfigurasi: &KonfigurasiNode) -> Result<Dompet, String> {
    let direktori = konfigurasi.direktori_data();
    std::fs::create_dir_all(&direktori)
        .map_err(|e| format!("gagal membuat direktori data {}: {e}", direktori.display()))?;

    let jalur = direktori.join("penambang-dev.key");

    if let Ok(isi) = std::fs::read_to_string(&jalur) {
        let kunci = isi.trim();
        if let Ok(dompet) = Dompet::dari_kunci_privat_hex(kunci) {
            return Ok(dompet);
        }
        eprintln!("  Berkas kunci penambang rusak, membuat kunci baru.");
    }

    let dompet = Dompet::buat_baru();
    std::fs::write(&jalur, dompet.kunci_privat_hex())
        .map_err(|e| format!("gagal menulis kunci penambang ke {}: {e}", jalur.display()))?;

    println!("  Kunci penambang pengembangan dibuat: {}", jalur.display());

    Ok(dompet)
}

/// Menghapus berkas data node.
fn hapus_data(konfigurasi: &KonfigurasiNode) -> Result<(), String> {
    let jalur = &konfigurasi.jalur_data;
    if jalur.exists() {
        std::fs::remove_file(jalur)
            .map_err(|e| format!("gagal menghapus {}: {e}", jalur.display()))?;
    }
    Ok(())
}

/// Mengikat port, mencoba port berikutnya bila sudah dipakai.
async fn bind_dengan_fallback(
    konfigurasi: &KonfigurasiNode,
    _alamat: &SocketAddr,
) -> Result<tokio::net::TcpListener, String> {
    let port_awal = konfigurasi.port;
    let mut port = port_awal;

    loop {
        let kandidat: SocketAddr = format!("{}:{}", konfigurasi.alamat_bind, port)
            .parse()
            .map_err(|e| format!("alamat socket tidak valid: {e}"))?;

        match tokio::net::TcpListener::bind(kandidat).await {
            Ok(pendengar) => {
                if port != port_awal {
                    println!("  Port {port_awal} sedang dipakai, memakai port {port}.");
                }
                return Ok(pendengar);
            }
            Err(galat) if galat.kind() == std::io::ErrorKind::AddrInUse => {
                if port >= port_awal.saturating_add(20) {
                    return Err(format!(
                        "port {port_awal}-{port} semuanya dipakai. \
                         Hentikan node lain atau jalankan dengan --port <PORT>."
                    ));
                }
                port += 1;
            }
            Err(galat) => {
                return Err(format!("gagal mengikat {kandidat}: {galat}"));
            }
        }
    }
}

/// Menunggu sinyal Ctrl+C atau SIGTERM.
async fn sinyal_berhenti() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut terminasi = match signal(SignalKind::terminate()) {
            Ok(stream) => stream,
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
                return;
            }
        };

        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminasi.recv() => {}
        }
    }

    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Memotong string panjang untuk ditampilkan di terminal.
fn potong(teks: &str, panjang: usize) -> String {
    if teks.chars().count() <= panjang {
        return teks.to_string();
    }
    let awal: String = teks.chars().take(panjang).collect();
    format!("{awal}...")
}
