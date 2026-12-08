//! Penyajian aset web hasil build Leptos.
//!
//! Aplikasi web adalah SPA: seluruh rute ditangani perute di sisi klien. Karena
//! itu server harus mengembalikan `index.html` untuk jalur yang tidak dikenal,
//! bukan 404. Bila hasil build belum ada, server menampilkan halaman panduan
//! yang jelas alih-alih galat kosong.

use std::path::PathBuf;

use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

/// Membangun router yang menyajikan direktori hasil build web.
pub fn router_statis(direktori: PathBuf) -> Router {
    let indeks = direktori.join("index.html");

    if indeks.is_file() {
        let layanan = ServeDir::new(&direktori).fallback(ServeFile::new(indeks));
        Router::new().fallback_service(layanan)
    } else {
        Router::new().fallback(handler_belum_dibangun)
    }
}

/// Halaman panduan ketika `dist` belum ada.
async fn handler_belum_dibangun() -> Response {
    (StatusCode::OK, Html(halaman_panduan())).into_response()
}

fn halaman_panduan() -> String {
    r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>NusaChain — Antarmuka web belum dibangun</title>
<style>
  :root { color-scheme: dark; }
  * { box-sizing: border-box; }
  body {
    margin: 0; min-height: 100vh; display: grid; place-items: center;
    background: #070b14; color: #e6edf7;
    font-family: "Plus Jakarta Sans", ui-sans-serif, system-ui, sans-serif;
    padding: 32px;
  }
  main { max-width: 640px; }
  .tanda {
    display: inline-flex; align-items: center; gap: 10px; margin-bottom: 28px;
    font-weight: 700; letter-spacing: -0.02em; font-size: 18px;
  }
  .tanda span { color: #2dd4bf; }
  h1 { font-size: 30px; line-height: 1.2; letter-spacing: -0.03em; margin: 0 0 14px; }
  p { color: #93a4bf; line-height: 1.7; margin: 0 0 22px; }
  pre {
    background: #0c121f; border: 1px solid rgba(255,255,255,.08); border-radius: 12px;
    padding: 18px 20px; overflow-x: auto; font-size: 13.5px; line-height: 1.7;
    font-family: "JetBrains Mono", ui-monospace, monospace; color: #cfe0f5;
  }
  code { color: #2dd4bf; }
  .catatan { font-size: 13px; color: #6b7d99; }
  a { color: #2dd4bf; }
</style>
</head>
<body>
<main>
  <div class="tanda">NUSA<span>CHAIN</span></div>
  <h1>Antarmuka web belum dibangun</h1>
  <p>
    Node dan REST API sudah berjalan, tetapi bundel WebAssembly untuk explorer
    belum ada di direktori hasil build. Jalankan perintah berikut dari akar
    proyek, lalu muat ulang halaman ini.
  </p>
<pre><code># 1. Pasang target wasm dan Trunk (sekali saja)
rustup target add wasm32-unknown-unknown
cargo install trunk --locked

# 2. Bangun antarmuka Leptos
trunk build --release apps/nusachain-web/index.html</code></pre>
  <p class="catatan">
    Selama proses build, API tetap dapat diakses langsung:
    <a href="/api/v1/health">/api/v1/health</a> &middot;
    <a href="/api/v1/ringkasan">/api/v1/ringkasan</a> &middot;
    <a href="/api/v1/openapi.json">/api/v1/openapi.json</a>
  </p>
</main>
</body>
</html>"#
        .to_string()
}
