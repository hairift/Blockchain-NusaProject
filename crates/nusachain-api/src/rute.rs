//! Definisi rute dan handler HTTP.

use std::path::PathBuf;

use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{middleware, Json, Router};
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

use nusachain_core::blok::Blok;
use nusachain_core::encoding::encode_blok;
use nusachain_core::transaksi::Transaksi;
use nusachain_node::penambang;
use nusachain_node::runtime::StatusBersama;
use nusachain_node::GalatNode;

use crate::dto::{
    ParamsAktivitas, ParamsCari, ParamsHalaman, PermintaanFaucet, PermintaanPenambanganOtomatis,
    PermintaanTambang, ResponFaucet, ResponKesehatan, RingkasBlok,
};
use crate::galat::{gagal, sukses, sukses_halaman, Meta};
use crate::pembatas::{batasi_laju, PembatasLaju};
use crate::statis::router_statis;
use crate::ws::{handler_ws, StatusRealtime};

/// Ukuran maksimum body permintaan (256 KiB).
const BATAS_BODY_BYTE: usize = 256 * 1024;

/// Membangun router lengkap: API v1, WebSocket, dan aset web.
pub fn bangun_router(
    node: StatusBersama,
    direktori_web: PathBuf,
    batas_permintaan_per_menit: u32,
) -> Router {
    let realtime = StatusRealtime::baru(node.clone());
    let pembatas = PembatasLaju::baru(batas_permintaan_per_menit);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Endpoint baca: bebas dibatasi agar explorer tetap responsif.
    let rute_baca = Router::new()
        .route("/api/v1", get(handler_indeks_api))
        .route("/api/v1/health", get(handler_kesehatan))
        .route("/api/v1/ringkasan", get(handler_ringkasan))
        .route("/api/v1/jaringan", get(handler_jaringan))
        .route("/api/v1/aktivitas", get(handler_aktivitas))
        .route("/api/v1/rantai", get(handler_rantai))
        .route("/api/v1/rantai/tinggi", get(handler_tinggi))
        .route("/api/v1/blok", get(handler_daftar_blok))
        .route("/api/v1/blok/:tinggi", get(handler_detail_blok))
        .route(
            "/api/v1/blok/:tinggi/bukti/:posisi",
            get(handler_bukti_merkle),
        )
        .route("/api/v1/transaksi", get(handler_daftar_transaksi))
        .route("/api/v1/transaksi/:hash", get(handler_detail_transaksi))
        .route("/api/v1/akun/:alamat", get(handler_detail_akun))
        .route("/api/v1/mempool", get(handler_mempool))
        .route("/api/v1/cari", get(handler_cari))
        .route("/api/v1/openapi.json", get(handler_openapi))
        .with_state(node.clone());

    // Endpoint mutasi: dibatasi laju per alamat IP.
    let rute_tulis = Router::new()
        .route("/api/v1/transaksi", post(handler_kirim_transaksi))
        .route("/api/v1/tambang", post(handler_tambang))
        .route("/api/v1/tambang/batal", post(handler_batal_tambang))
        .route("/api/v1/faucet", post(handler_faucet))
        .route(
            "/api/v1/penambangan-otomatis",
            post(handler_penambangan_otomatis),
        )
        .layer(middleware::from_fn_with_state(pembatas, batasi_laju))
        .with_state(node);

    let rute_realtime = Router::new()
        .route("/api/v1/ws", get(handler_ws))
        .with_state(realtime);

    let api = Router::new()
        .merge(rute_baca)
        .merge(rute_tulis)
        .merge(rute_realtime);

    // Router statis hanya memiliki fallback, sehingga aman digabung dengan API.
    api.merge(router_statis(direktori_web))
        .layer(RequestBodyLimitLayer::new(BATAS_BODY_BYTE))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

// ---------------------------------------------------------------- endpoint baca

/// Daftar endpoint yang tersedia.
///
/// Menyertakan batas laju yang benar-benar berlaku pada node ini, sehingga
/// dokumentasi di antarmuka tidak perlu menebak angkanya.
async fn handler_indeks_api(State(node): State<StatusBersama>) -> Response {
    let batas_tulis = {
        let node = node.read().await;
        node.konfigurasi().batas_permintaan_per_menit
    };

    sukses(json!({
        "nama": "NusaChain REST API",
        "versi": "v1",
        "dokumentasi": "/api/v1/openapi.json",
        "batas_tulis_per_menit": batas_tulis,
        "endpoint": [
            "GET /api/v1/health",
            "GET /api/v1/ringkasan",
            "GET /api/v1/jaringan",
            "GET /api/v1/aktivitas?jam=24",
            "GET /api/v1/rantai",
            "GET /api/v1/rantai/tinggi",
            "GET /api/v1/blok?halaman=1&per_halaman=20",
            "GET /api/v1/blok/:tinggi",
            "GET /api/v1/blok/:tinggi/bukti/:posisi",
            "GET /api/v1/transaksi?halaman=1&per_halaman=20",
            "GET /api/v1/transaksi/:hash",
            "GET /api/v1/akun/:alamat",
            "GET /api/v1/mempool",
            "GET /api/v1/cari?q=:kueri",
            "POST /api/v1/transaksi",
            "POST /api/v1/tambang",
            "POST /api/v1/tambang/batal",
            "POST /api/v1/faucet",
            "POST /api/v1/penambangan-otomatis",
            "WS /api/v1/ws"
        ]
    }))
}

/// Pemeriksaan kesehatan node.
async fn handler_kesehatan(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    let ringkasan = node.ringkasan();

    sukses(ResponKesehatan {
        status: "sehat".to_string(),
        versi: ringkasan.versi,
        jaringan: ringkasan.id_jaringan,
        tinggi: ringkasan.tinggi,
        uptime_detik: ringkasan.uptime_detik,
        sedang_menambang: ringkasan.sedang_menambang,
        pelanggan_realtime: node.jumlah_pelanggan(),
    })
}

/// Ringkasan kondisi rantai.
async fn handler_ringkasan(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    sukses(node.ringkasan())
}

/// Statistik jaringan.
async fn handler_jaringan(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    sukses(node.statistik_jaringan())
}

/// Aktivitas transaksi per jam.
async fn handler_aktivitas(
    State(node): State<StatusBersama>,
    Query(params): Query<ParamsAktivitas>,
) -> Response {
    let node = node.read().await;
    sukses(node.aktivitas_per_jam(params.jam))
}

/// Seluruh blok pada rantai (hati-hati pada rantai panjang).
async fn handler_rantai(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    let blok: Vec<Blok> = node.rantai().daftar_blok.clone();
    let meta = Meta::baru(1, blok.len().max(1), blok.len());
    sukses_halaman(blok, meta)
}

/// Ketinggian rantai.
async fn handler_tinggi(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    sukses(json!({
        "tinggi": node.rantai().tinggi(),
        "hash_pucuk": node.rantai().blok_terakhir().map(|b| b.hash.clone()).unwrap_or_default(),
    }))
}

/// Daftar blok dengan paginasi, terbaru lebih dulu.
async fn handler_daftar_blok(
    State(node): State<StatusBersama>,
    Query(params): Query<ParamsHalaman>,
) -> Response {
    let params = params.normalisasi();
    let node = node.read().await;

    let total = node.rantai().jumlah_blok();
    let mulai = params.offset();
    let daftar: Vec<RingkasBlok> = node
        .blok_terbaru(mulai + params.per_halaman)
        .into_iter()
        .skip(mulai)
        .map(|blok| ringkas_blok(&blok))
        .collect();

    sukses_halaman(
        daftar,
        Meta::baru(params.halaman, params.per_halaman, total),
    )
}

/// Detail satu blok.
async fn handler_detail_blok(
    State(node): State<StatusBersama>,
    Path(tinggi): Path<u64>,
) -> Response {
    let node = node.read().await;
    match node.blok(tinggi) {
        Ok(blok) => sukses(blok),
        Err(galat) => gagal(galat),
    }
}

/// Bukti inklusi Merkle untuk satu transaksi pada blok.
async fn handler_bukti_merkle(
    State(node): State<StatusBersama>,
    Path((tinggi, posisi)): Path<(u64, usize)>,
) -> Response {
    let node = node.read().await;

    let blok = match node.blok(tinggi) {
        Ok(blok) => blok,
        Err(galat) => return gagal(galat),
    };

    match blok.bukti_transaksi(posisi) {
        Some(bukti) => sukses(bukti),
        None => gagal(GalatNode::TidakDitemukan(format!(
            "transaksi pada posisi {posisi} tidak ada di blok #{tinggi}"
        ))),
    }
}

/// Daftar transaksi dengan paginasi, terbaru lebih dulu.
async fn handler_daftar_transaksi(
    State(node): State<StatusBersama>,
    Query(params): Query<ParamsHalaman>,
) -> Response {
    let params = params.normalisasi();
    let node = node.read().await;

    let total = node.penyimpanan().jumlah_transaksi().unwrap_or(0) as usize;
    let daftar = node
        .transaksi_terbaru(params.offset() + params.per_halaman)
        .into_iter()
        .skip(params.offset())
        .collect::<Vec<_>>();

    sukses_halaman(
        daftar,
        Meta::baru(params.halaman, params.per_halaman, total),
    )
}

/// Detail satu transaksi.
async fn handler_detail_transaksi(
    State(node): State<StatusBersama>,
    Path(hash): Path<String>,
) -> Response {
    let node = node.read().await;
    match node.transaksi(&hash) {
        Ok(catatan) => sukses(catatan),
        Err(galat) => gagal(galat),
    }
}

/// Detail satu akun beserta riwayat transaksi.
async fn handler_detail_akun(
    State(node): State<StatusBersama>,
    Path(alamat): Path<String>,
) -> Response {
    let node = node.read().await;
    match node.info_akun(&alamat) {
        Ok(info) => sukses(info),
        Err(galat) => gagal(galat),
    }
}

/// Antrean mempool.
async fn handler_mempool(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    let mempool = node.mempool();

    sukses(json!({
        "jumlah": mempool.jumlah(),
        "kapasitas": mempool.kapasitas,
        "biaya_minimum": mempool.biaya_minimum,
        "total_biaya": mempool.total_biaya(),
        "entri": mempool.entri,
    }))
}

/// Pencarian global.
async fn handler_cari(
    State(node): State<StatusBersama>,
    Query(params): Query<ParamsCari>,
) -> Response {
    if params.q.trim().is_empty() {
        return gagal(GalatNode::PermintaanTidakValid(
            "parameter q tidak boleh kosong".to_string(),
        ));
    }

    let node = node.read().await;
    sukses(node.cari(&params.q))
}

/// Spesifikasi OpenAPI untuk endpoint yang benar-benar tersedia.
async fn handler_openapi() -> Response {
    sukses(spesifikasi_openapi())
}

// -------------------------------------------------------------- endpoint mutasi

/// Menerima transaksi transfer bertanda tangan.
async fn handler_kirim_transaksi(
    State(node): State<StatusBersama>,
    Json(mut transaksi): Json<Transaksi>,
) -> Response {
    // Hash selalu dihitung ulang di server agar masukan klien tidak dipercaya.
    transaksi.hash = transaksi.hitung_ulang_hash();

    let mut node = node.write().await;
    match node.kirim_transaksi(transaksi) {
        Ok(transaksi) => sukses(transaksi),
        Err(galat) => gagal(galat),
    }
}

/// Menambang satu blok.
async fn handler_tambang(
    State(node): State<StatusBersama>,
    Json(permintaan): Json<PermintaanTambang>,
) -> Response {
    match penambang::tambang_sekali(node, permintaan.alamat_penambang).await {
        Ok(blok) => sukses(blok),
        Err(galat) => gagal(galat),
    }
}

/// Membatalkan penambangan yang sedang berjalan.
async fn handler_batal_tambang(State(node): State<StatusBersama>) -> Response {
    let node = node.read().await;
    node.batalkan_penambangan();
    sukses(json!({ "pesan": "permintaan pembatalan penambangan dikirim" }))
}

/// Klaim faucet testnet.
async fn handler_faucet(
    State(node): State<StatusBersama>,
    Json(permintaan): Json<PermintaanFaucet>,
) -> Response {
    let mut node = node.write().await;
    let jumlah = node.faucet().jumlah();
    let jeda_detik = node.faucet().jeda_detik();

    match node.klaim_faucet(&permintaan.alamat) {
        Ok(transaksi) => sukses(ResponFaucet {
            transaksi,
            jumlah,
            jeda_detik,
        }),
        Err(galat) => gagal(galat),
    }
}

/// Mengaktifkan atau menonaktifkan penambangan otomatis.
async fn handler_penambangan_otomatis(
    State(node): State<StatusBersama>,
    Json(permintaan): Json<PermintaanPenambanganOtomatis>,
) -> Response {
    let mut node = node.write().await;
    node.atur_penambangan_otomatis(permintaan.aktif);

    sukses(json!({
        "penambangan_otomatis": node.penambangan_otomatis(),
        "sedang_menambang": node.sedang_menambang(),
    }))
}

// ------------------------------------------------------------------- pembantu

/// Membentuk ringkasan blok untuk daftar.
fn ringkas_blok(blok: &Blok) -> RingkasBlok {
    RingkasBlok {
        indeks: blok.indeks,
        hash: blok.hash.clone(),
        hash_sebelumnya: blok.hash_sebelumnya.clone(),
        waktu_dibuat: blok.waktu_dibuat,
        tingkat_kesulitan: blok.tingkat_kesulitan,
        nonce: blok.nonce,
        jumlah_transaksi: blok.daftar_transaksi.len(),
        jumlah_transfer: blok.jumlah_transfer(),
        penambang: blok.alamat_penambang().map(str::to_string),
        total_nilai: blok.total_nilai_transfer(),
        total_biaya: blok.total_biaya().unwrap_or(0),
        ukuran_byte: encode_blok(blok).len(),
    }
}

/// Spesifikasi OpenAPI 3.1 ringkas.
fn spesifikasi_openapi() -> serde_json::Value {
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "NusaChain REST API",
            "version": "1.0.0",
            "description": "API node NusaChain. Seluruh respons memakai amplop { sukses, data, meta, galat }."
        },
        "servers": [{ "url": "/" }],
        "paths": {
            "/api/v1/health": { "get": { "summary": "Status kesehatan node", "tags": ["Sistem"] } },
            "/api/v1/ringkasan": { "get": { "summary": "Ringkasan rantai untuk dasbor", "tags": ["Sistem"] } },
            "/api/v1/jaringan": { "get": { "summary": "Statistik jaringan", "tags": ["Sistem"] } },
            "/api/v1/aktivitas": {
                "get": {
                    "summary": "Aktivitas transaksi per jam",
                    "tags": ["Sistem"],
                    "parameters": [{
                        "name": "jam", "in": "query", "required": false,
                        "schema": { "type": "integer", "minimum": 1, "maximum": 168, "default": 24 }
                    }]
                }
            },
            "/api/v1/blok": {
                "get": {
                    "summary": "Daftar blok dengan paginasi",
                    "tags": ["Blok"],
                    "parameters": [
                        { "name": "halaman", "in": "query", "schema": { "type": "integer", "minimum": 1, "default": 1 } },
                        { "name": "per_halaman", "in": "query", "schema": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 } }
                    ]
                }
            },
            "/api/v1/blok/{tinggi}": {
                "get": {
                    "summary": "Detail blok berdasarkan ketinggian",
                    "tags": ["Blok"],
                    "parameters": [{ "name": "tinggi", "in": "path", "required": true, "schema": { "type": "integer" } }]
                }
            },
            "/api/v1/blok/{tinggi}/bukti/{posisi}": {
                "get": {
                    "summary": "Bukti inklusi Merkle transaksi pada blok",
                    "tags": ["Blok"],
                    "parameters": [
                        { "name": "tinggi", "in": "path", "required": true, "schema": { "type": "integer" } },
                        { "name": "posisi", "in": "path", "required": true, "schema": { "type": "integer" } }
                    ]
                }
            },
            "/api/v1/transaksi": {
                "get": {
                    "summary": "Daftar transaksi terkonfirmasi",
                    "tags": ["Transaksi"],
                    "parameters": [
                        { "name": "halaman", "in": "query", "schema": { "type": "integer", "minimum": 1, "default": 1 } },
                        { "name": "per_halaman", "in": "query", "schema": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 } }
                    ]
                },
                "post": {
                    "summary": "Mengirim transaksi transfer bertanda tangan",
                    "tags": ["Transaksi"],
                    "requestBody": {
                        "required": true,
                        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Transaksi" } } }
                    }
                }
            },
            "/api/v1/transaksi/{hash}": {
                "get": {
                    "summary": "Detail transaksi berdasarkan hash",
                    "tags": ["Transaksi"],
                    "parameters": [{ "name": "hash", "in": "path", "required": true, "schema": { "type": "string" } }]
                }
            },
            "/api/v1/akun/{alamat}": {
                "get": {
                    "summary": "Saldo, nonce, dan riwayat akun",
                    "tags": ["Akun"],
                    "parameters": [{ "name": "alamat", "in": "path", "required": true, "schema": { "type": "string", "pattern": "^[0-9a-f]{64}$" } }]
                }
            },
            "/api/v1/mempool": { "get": { "summary": "Antrean transaksi menunggu", "tags": ["Transaksi"] } },
            "/api/v1/cari": {
                "get": {
                    "summary": "Pencarian global (blok, transaksi, akun)",
                    "tags": ["Sistem"],
                    "parameters": [{ "name": "q", "in": "query", "required": true, "schema": { "type": "string" } }]
                }
            },
            "/api/v1/tambang": {
                "post": {
                    "summary": "Menambang satu blok",
                    "tags": ["Penambangan"],
                    "requestBody": {
                        "required": false,
                        "content": { "application/json": { "schema": {
                            "type": "object",
                            "properties": { "alamat_penambang": { "type": "string", "pattern": "^[0-9a-f]{64}$" } }
                        } } }
                    }
                }
            },
            "/api/v1/tambang/batal": { "post": { "summary": "Membatalkan penambangan berjalan", "tags": ["Penambangan"] } },
            "/api/v1/penambangan-otomatis": {
                "post": {
                    "summary": "Mengatur penambangan otomatis",
                    "tags": ["Penambangan"],
                    "requestBody": {
                        "required": true,
                        "content": { "application/json": { "schema": {
                            "type": "object", "required": ["aktif"],
                            "properties": { "aktif": { "type": "boolean" } }
                        } } }
                    }
                }
            },
            "/api/v1/faucet": {
                "post": {
                    "summary": "Klaim koin testnet",
                    "tags": ["Faucet"],
                    "requestBody": {
                        "required": true,
                        "content": { "application/json": { "schema": {
                            "type": "object", "required": ["alamat"],
                            "properties": { "alamat": { "type": "string", "pattern": "^[0-9a-f]{64}$" } }
                        } } }
                    }
                }
            }
        },
        "components": {
            "schemas": {
                "Transaksi": {
                    "type": "object",
                    "required": ["jenis", "pengirim", "penerima", "jumlah", "biaya_transaksi", "nonce", "tanda_tangan", "hash"],
                    "properties": {
                        "jenis": { "type": "string", "enum": ["transfer", "hadiah_penambang", "faucet", "genesis"] },
                        "pengirim": { "type": "string", "description": "Alamat Ed25519 64 karakter heksadesimal" },
                        "penerima": { "type": "string" },
                        "jumlah": { "type": "integer", "minimum": 1, "description": "Satuan terkecil (1 NUSA = 100000000)" },
                        "biaya_transaksi": { "type": "integer", "minimum": 10000 },
                        "nonce": { "type": "integer", "minimum": 1 },
                        "tanda_tangan": { "type": "string", "description": "Tanda tangan Ed25519 128 karakter heksadesimal" },
                        "hash": { "type": "string", "description": "Diabaikan klien; server selalu menghitung ulang" }
                    }
                },
                "Galat": {
                    "type": "object",
                    "properties": {
                        "sukses": { "type": "boolean", "const": false },
                        "galat": {
                            "type": "object",
                            "properties": {
                                "kode": { "type": "string" },
                                "pesan": { "type": "string" }
                            }
                        }
                    }
                }
            }
        }
    })
}
