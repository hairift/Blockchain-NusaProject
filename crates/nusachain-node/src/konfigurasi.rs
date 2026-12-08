//! Konfigurasi node.
//!
//! Seluruh konfigurasi dibaca dari variabel lingkungan dengan nilai bawaan yang
//! aman untuk pengembangan lokal. Tidak ada kredensial yang disimpan di sini.

use std::net::SocketAddr;
use std::path::PathBuf;

use nusachain_core::konstanta::WAKTU_BLOK_TARGET_DETIK;

/// Konfigurasi satu node NusaChain.
#[derive(Debug, Clone)]
pub struct KonfigurasiNode {
    /// Direktori tempat basis data dan berkas node disimpan.
    pub jalur_data: PathBuf,
    /// Port HTTP.
    pub port: u16,
    /// Alamat bind. Bawaan hanya `127.0.0.1` agar node tidak terbuka ke jaringan.
    pub alamat_bind: String,
    /// Nama jaringan yang ditampilkan pada antarmuka.
    pub id_jaringan: String,
    /// Mengaktifkan penambangan otomatis di latar belakang.
    pub penambangan_otomatis: bool,
    /// Alamat penerima hadiah untuk penambangan otomatis.
    pub alamat_penambang_otomatis: Option<String>,
    /// Mengaktifkan faucet testnet.
    pub faucet_aktif: bool,
    /// Interval pemeriksaan penambang otomatis, dalam detik.
    pub interval_penambang_detik: u64,
    /// Batas permintaan API per menit per alamat IP.
    pub batas_permintaan_per_menit: u32,
    /// Direktori aset web hasil build Leptos.
    pub direktori_web: PathBuf,
}

impl Default for KonfigurasiNode {
    fn default() -> Self {
        Self {
            jalur_data: PathBuf::from("data/nusachain.redb"),
            port: 3000,
            alamat_bind: "127.0.0.1".to_string(),
            id_jaringan: "localnet".to_string(),
            penambangan_otomatis: true,
            alamat_penambang_otomatis: None,
            faucet_aktif: true,
            interval_penambang_detik: (WAKTU_BLOK_TARGET_DETIK / 2).max(1) as u64,
            batas_permintaan_per_menit: 600,
            direktori_web: PathBuf::from("apps/nusachain-web/dist"),
        }
    }
}

impl KonfigurasiNode {
    /// Membaca konfigurasi dari variabel lingkungan.
    ///
    /// Variabel yang dikenali:
    ///
    /// | Variabel | Bawaan |
    /// | --- | --- |
    /// | `NUSACHAIN_DATA` | `data/nusachain.redb` |
    /// | `NUSACHAIN_PORT` / `PORT` | `3000` |
    /// | `NUSACHAIN_BIND` | `127.0.0.1` |
    /// | `NUSACHAIN_JARINGAN` | `localnet` |
    /// | `NUSACHAIN_AUTO_MINING` | `true` |
    /// | `NUSACHAIN_MINER` | (kosong) |
    /// | `NUSACHAIN_FAUCET` | `true` |
    /// | `NUSACHAIN_WEB_DIST` | `apps/nusachain-web/dist` |
    pub fn dari_env() -> Self {
        let bawaan = Self::default();

        let jalur_data = std::env::var("NUSACHAIN_DATA")
            .map(PathBuf::from)
            .unwrap_or(bawaan.jalur_data);

        let port = std::env::var("NUSACHAIN_PORT")
            .or_else(|_| std::env::var("PORT"))
            .ok()
            .and_then(|nilai| nilai.parse().ok())
            .unwrap_or(bawaan.port);

        let alamat_bind = std::env::var("NUSACHAIN_BIND").unwrap_or(bawaan.alamat_bind);

        let id_jaringan = std::env::var("NUSACHAIN_JARINGAN").unwrap_or(bawaan.id_jaringan);

        let penambangan_otomatis = baca_bool("NUSACHAIN_AUTO_MINING", bawaan.penambangan_otomatis);

        let alamat_penambang_otomatis = std::env::var("NUSACHAIN_MINER")
            .ok()
            .filter(|nilai| !nilai.trim().is_empty());

        let faucet_aktif = baca_bool("NUSACHAIN_FAUCET", bawaan.faucet_aktif);

        let direktori_web = std::env::var("NUSACHAIN_WEB_DIST")
            .map(PathBuf::from)
            .unwrap_or(bawaan.direktori_web);

        Self {
            jalur_data,
            port,
            alamat_bind,
            id_jaringan,
            penambangan_otomatis,
            alamat_penambang_otomatis,
            faucet_aktif,
            interval_penambang_detik: bawaan.interval_penambang_detik,
            batas_permintaan_per_menit: bawaan.batas_permintaan_per_menit,
            direktori_web,
        }
    }

    /// Alamat socket lengkap untuk server HTTP.
    pub fn alamat_socket(&self) -> Result<SocketAddr, String> {
        format!("{}:{}", self.alamat_bind, self.port)
            .parse()
            .map_err(|e| format!("alamat bind tidak valid: {e}"))
    }

    /// Direktori data (induk dari berkas basis data).
    pub fn direktori_data(&self) -> PathBuf {
        self.jalur_data
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("data"))
    }
}

/// Membaca boolean dari variabel lingkungan dengan nilai bawaan.
fn baca_bool(nama: &str, bawaan: bool) -> bool {
    match std::env::var(nama) {
        Ok(nilai) => matches!(
            nilai.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "ya" | "yes" | "on"
        ),
        Err(_) => bawaan,
    }
}
