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

    let alamat_server: SocketAddr = "127.0.0.1:3000".parse().expect("Format alamat socket tidak valid");
    println!("\n🌐 Node REST API & Web Explorer Aktif di: http://{}", alamat_server);
    println!("   - Web Block Explorer: http://{}/", alamat_server);
    println!("   - API Rantai: http://{}/api/rantai", alamat_server);
    println!("   - API Status Mempool: http://{}/api/mempool", alamat_server);
    println!("\nTekan CTRL+C untuk mematikan node.\n");

    let listener = tokio::net::TcpListener::bind(alamat_server).await.expect("Gagal mengikat port TCP");
    axum::serve(listener, app).await.expect("Galat pada server HTTP");
}
