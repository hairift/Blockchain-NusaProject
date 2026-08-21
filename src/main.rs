use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use nusa_chain::api::{bangun_router, StatusBersama, StatusNode};

#[tokio::main]
async fn main() {
    // Inisialisasi logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    println!("==================================================================");
    println!("   🚀 NUSACHAIN NODE - SISTEM BLOCKCHAIN EDUKATIF & DETERMINISTIK  ");
    println!("==================================================================");

    // Inisialisasi Status Node
    let node = StatusNode::baru();
    let blok_genesis = node.rantai.blok_terakhir();

    println!("✅ Blok Genesis Berhasil Dimuat!");
    println!("   - Hash: {}", blok_genesis.hash);
    println!("   - Waktu: {}", blok_genesis.waktu_dibuat);
    println!("   - Target Kesulitan: {}", blok_genesis.tingkat_kesulitan);
    println!("   - Nonce: {}", blok_genesis.nonce);

    let status_bersama: StatusBersama = Arc::new(RwLock::new(node));

    // Bangun Router API dan Static Web Explorer
    let app = bangun_router(status_bersama);

    // Ambil port dari argumen CLI (misal: cargo run -- 3001) atau variabel PORT, default 3000
    let port_awal: u16 = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .or_else(|| std::env::var("PORT").ok().and_then(|p| p.parse().ok()))
        .unwrap_or(3000);

    // Logika pemilihan port pintar (otomatis mencoba port berikutnya jika port 3000 sedang aktif)
    let mut port_terpilih = port_awal;
    let (listener, alamat_server) = loop {
        let alamat_coba: SocketAddr = format!("127.0.0.1:{}", port_terpilih)
            .parse()
            .expect("Format alamat socket tidak valid");

        match tokio::net::TcpListener::bind(alamat_coba).await {
            Ok(l) => break (l, alamat_coba),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                if port_terpilih >= port_awal + 10 {
                    eprintln!("\n❌ Galat: Port {} s/d {} sedang digunakan oleh proses lain.", port_awal, port_terpilih);
                    eprintln!("💡 Tips: Hentikan instance node yang berjalan dengan menekan CTRL+C pada terminal yang aktif, atau jalankan dengan port baru: cargo run -- 3005\n");
                    return;
                }
                port_terpilih += 1;
            }
            Err(e) => {
                eprintln!("\n❌ Gagal mengikat port TCP: {}\n", e);
                return;
            }
        }
    };

    println!("\n🌐 Node REST API & Web Explorer Aktif di: http://{}", alamat_server);
    println!("   - Web Block Explorer: http://{}/", alamat_server);
    println!("   - API Rantai: http://{}/api/rantai", alamat_server);
    println!("   - API Status Mempool: http://{}/api/mempool", alamat_server);
    println!("\nTekan CTRL+C untuk mematikan node.\n");

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("Galat pada server HTTP: {}", e);
    }
}
