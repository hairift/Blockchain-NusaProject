<div align="center">

<img src="docs/branding/logo-nusachain.png" alt="NusaChain — Ekosistem Blockchain Indonesia" width="440" />

<br />

**Mesin blockchain edukatif yang ditulis dari nol dengan Rust,<br />lengkap dengan penjelajah blok berbasis Leptos (WASM).**

<br />

[![Rust](https://img.shields.io/badge/Rust-1.82%2B-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Leptos](https://img.shields.io/badge/Leptos-0.8-0ea5a4)](https://leptos.dev/)
[![License](https://img.shields.io/badge/Lisensi-MIT-10b981)](LICENSE)
[![Versi](https://img.shields.io/badge/versi-0.2.0-1f2937)](CHANGELOG.md)
[![Status](https://img.shields.io/badge/status-testnet%20lokal-f59e0b)](#batasan-yang-jujur)

</div>

---

## Tentang Proyek Ini

**NusaChain** adalah implementasi blockchain yang dibangun **dari nol** untuk tujuan
pembelajaran dan eksperimen: bukan fork Ethereum, bukan salinan proyek lain, dan bukan
pembungkus di atas framework blockchain yang sudah ada. Seluruh aturan konsensus,
encoding, struktur data, dan mesin status ditulis langsung di Rust.

Proyek ini mengejar dua hal sekaligus:

1. **Kebenaran teknis.** Hash blok dihitung dari encoding biner kanonik (bukan JSON),
   akar Merkle dibangun dengan pemisahan domain, saldo memakai bilangan bulat satuan
   terkecil, dan setiap perubahan state divalidasi ulang sebelum ditulis.
2. **Kualitas antarmuka.** Penjelajah blok dirancang dengan disiplin visual yang setara
   dengan produk komersial — tipografi rapat, satu aksen warna, tabel padat, dan mode
   terang/gelap — bukan templat dashboard generik.

### Batasan yang jujur

Kami memilih menyatakan ini di depan daripada menutupinya:

| Klaim | Kenyataan |
| --- | --- |
| "Desentralisasi" | **Belum.** Saat ini node berjalan tunggal. Lapisan sinkronisasi peer-to-peer belum diimplementasikan. |
| "Uang sungguhan" | **Bukan.** NUSA tidak punya nilai ekonomi. Ini token testnet untuk latihan. |
| "Siap produksi" | **Belum.** Belum ada audit keamanan eksternal, belum ada uji beban, dan data disimpan di satu berkas lokal. |
| "Konsensus terdistribusi" | **Sebagian.** Aturan pemilihan rantai terberat sudah ada dan teruji, tetapi belum ada jaringan yang menjalankannya. |
| "Dompet aman" | **Untuk latihan.** Kunci privat tidak pernah dikirim ke server, tetapi disimpan di `localStorage` tanpa enkripsi tambahan. |

Yang **sudah** benar-benar berjalan: Proof-of-Work dengan penyesuaian kesulitan,
penandatanganan Ed25519, buku besar berbasis akun dengan proteksi nonce, penyimpanan
persisten yang tahan restart, API HTTP dengan pembatasan laju, WebSocket realtime, dan
penjelajah blok yang membaca data asli dari node.

---

## Tangkapan Layar

Seluruh gambar di bawah diambil dari aplikasi yang benar-benar berjalan — bukan mockup.

<table>
<tr>
<td width="50%"><img src="screenshots/01-dasbor-gelap.png" alt="Dasbor mode gelap" /><br /><sub><b>Dasbor</b> — mode gelap, ringkasan jaringan dan aktivitas 24 jam terakhir.</sub></td>
<td width="50%"><img src="screenshots/02-dasbor-terang.png" alt="Dasbor mode terang" /><br /><sub><b>Dasbor</b> — mode terang. Tema tersimpan di peramban.</sub></td>
</tr>
<tr>
<td><img src="screenshots/03-blok.png" alt="Daftar blok" /><br /><sub><b>Daftar blok</b> — paginasi sisi server, waktu relatif, dan penambang.</sub></td>
<td><img src="screenshots/04-detail-blok.png" alt="Detail blok" /><br /><sub><b>Detail blok</b> — header lengkap, akar Merkle, dan daftar transaksi.</sub></td>
</tr>
<tr>
<td><img src="screenshots/05-transaksi.png" alt="Daftar transaksi" /><br /><sub><b>Daftar transaksi</b> — seluruh transaksi terkonfirmasi.</sub></td>
<td><img src="screenshots/06-detail-transaksi.png" alt="Detail transaksi" /><br /><sub><b>Detail transaksi</b> — tanda tangan, nonce, dan blok konfirmasi.</sub></td>
</tr>
<tr>
<td><img src="screenshots/07-akun.png" alt="Detail akun" /><br /><sub><b>Detail akun</b> — saldo, nonce, dan riwayat transaksi.</sub></td>
<td><img src="screenshots/08-dompet.png" alt="Dompet" /><br /><sub><b>Dompet</b> — non-kustodial, penandatanganan terjadi di peramban.</sub></td>
</tr>
<tr>
<td><img src="screenshots/09-pengembang.png" alt="Portal pengembang" /><br /><sub><b>Portal pengembang</b> — referensi API sesuai implementasi nyata.</sub></td>
<td><img src="screenshots/10-jaringan.png" alt="Statistik node" /><br /><sub><b>Statistik node</b> — mempool, kesulitan, dan jalur penyimpanan.</sub></td>
</tr>
<tr>
<td><img src="screenshots/11-palet-perintah.png" alt="Palet perintah" /><br /><sub><b>Palet perintah</b> — <kbd>Ctrl</kbd>+<kbd>K</kbd> untuk lompat ke blok, transaksi, atau alamat.</sub></td>
<td><img src="screenshots/12-tentang.png" alt="Halaman tentang" /><br /><sub><b>Tentang</b> — arsitektur, batasan, dan peta jalan.</sub></td>
</tr>
</table>

---

## Mulai Cepat

### Prasyarat

| Perkakas | Versi | Catatan |
| --- | --- | --- |
| Rust | 1.82 atau lebih baru | `rustup` disarankan |
| Target wasm | `wasm32-unknown-unknown` | `rustup target add wasm32-unknown-unknown` |
| Trunk | 0.21+ | `cargo install trunk` atau unduh biner rilis |
| Binaryen | opsional | `wasm-opt` dipakai Trunk untuk mengecilkan `.wasm` |

### 1. Bangun antarmuka web

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked

cd apps/nusachain-web
trunk build --release
```

Hasil build berada di `apps/nusachain-web/dist`. Node akan menyajikannya secara otomatis
dari direktori tersebut.

### 2. Jalankan node

```bash
cargo run --release
```

Buka <http://127.0.0.1:3000>.

Saat pertama kali dijalankan, node akan:

- membuat basis data di `data/nusachain.redb`,
- menambang blok genesis,
- membuat kunci penambang pengembangan di `data/penambang-dev.key`,
- menyalakan penambang otomatis agar rantai terus bertambah.

### 3. Coba API

```bash
# Kesehatan node
curl http://127.0.0.1:3000/api/v1/health

# Ringkasan jaringan
curl http://127.0.0.1:3000/api/v1/ringkasan

# Ambil 5 blok terbaru
curl "http://127.0.0.1:3000/api/v1/blok?per_halaman=5"

# Klaim faucet testnet (10 NUSA)
curl -X POST http://127.0.0.1:3000/api/v1/faucet \
  -H 'content-type: application/json' \
  -d '{"alamat":"<alamat-ed25519-hex-64-karakter>"}'
```

### 4. Jalankan pengujian

```bash
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

---

## Perintah CLI

```
nusachain [OPSI]

OPSI
  -p, --port <PORT>        Port HTTP (bawaan 3000, otomatis naik bila terpakai)
      --reset              Hapus basis data sebelum start
      --bangun-ulang-indeks
                           Bangun ulang tabel indeks dari tabel blok
      --tanpa-penambang    Matikan penambang otomatis
  -h, --help               Tampilkan bantuan
```

## Konfigurasi

Seluruh konfigurasi dibaca dari variabel lingkungan. Tidak ada kredensial di dalam kode.

| Variabel | Bawaan | Keterangan |
| --- | --- | --- |
| `NUSACHAIN_DATA` | `data/nusachain.redb` | Lokasi berkas basis data |
| `NUSACHAIN_PORT` / `PORT` | `3000` | Port HTTP |
| `NUSACHAIN_BIND` | `127.0.0.1` | Alamat bind. Bawaan sengaja lokal saja |
| `NUSACHAIN_JARINGAN` | `localnet` | Label jaringan pada antarmuka |
| `NUSACHAIN_AUTO_MINING` | `true` | Penambangan otomatis di latar belakang |
| `NUSACHAIN_MINER` | — | Alamat penerima hadiah penambang otomatis |
| `NUSACHAIN_FAUCET` | `true` | Mengaktifkan faucet testnet |
| `NUSACHAIN_WEB_DIST` | `apps/nusachain-web/dist` | Direktori aset web |
| `RUST_LOG` | `info` | Tingkat log (`nusachain=debug` untuk detail) |

---

## Arsitektur Singkat

```
┌──────────────────────────────────────────────────────────────┐
│  apps/nusachain-web   Leptos 0.8 · WASM · CSR                │
│  Dompet menandatangani transaksi di peramban (Ed25519)       │
└───────────────────────────┬──────────────────────────────────┘
                            │ HTTP /api/v1  ·  WebSocket /ws
┌───────────────────────────▼──────────────────────────────────┐
│  crates/nusachain-api   Axum · DTO · pembatas laju · WS      │
├──────────────────────────────────────────────────────────────┤
│  crates/nusachain-node  Runtime · faucet · penambang         │
├──────────────────────────────────────────────────────────────┤
│  crates/nusachain-storage   redb (ACID) · indeks turunan     │
├──────────────────────────────────────────────────────────────┤
│  crates/nusachain-core                                      │
│    encoding · kripto · transaksi · blok · rantai             │
│    konsensus · status · mempool · dompet · konstanta         │
└──────────────────────────────────────────────────────────────┘
```

Pemisahan ini disengaja: `nusachain-core` tidak tahu apa-apa soal HTTP maupun disk,
sehingga aturan konsensus bisa diuji sebagai fungsi murni dan dipakai ulang oleh
peramban untuk menandatangani transaksi dengan encoding yang identik.

Detail lengkap ada di [docs/ARSITEKTUR.md](docs/ARSITEKTUR.md).

---

## Dokumentasi

| Dokumen | Isi |
| --- | --- |
| [ARSITEKTUR.md](docs/ARSITEKTUR.md) | Peta crate, aliran data, keputusan desain |
| [KONSENSUS.md](docs/KONSENSUS.md) | Proof-of-Work, retarget kesulitan, pemilihan rantai |
| [TRANSAKSI.md](docs/TRANSAKSI.md) | Bentuk transaksi, nonce, biaya, encoding kanonik |
| [PENYIMPANAN.md](docs/PENYIMPANAN.md) | Skema redb, indeks turunan, pemulihan |
| [API.md](docs/API.md) | Referensi endpoint, skema galat, paginasi |
| [WALLET.md](docs/WALLET.md) | Alur dompet non-kustodial dan batas keamanannya |
| [KEAMANAN.md](docs/KEAMANAN.md) | Model ancaman, mitigasi, dan yang belum ditangani |
| [PANDUAN_PENGEMBANGAN.md](docs/PANDUAN_PENGEMBANGAN.md) | Gaya kode, alur kerja, cara menambah fitur |
| [DEPLOYMENT.md](docs/DEPLOYMENT.md) | Build rilis, Docker, operasi node |
| [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | Gejala umum dan penyebabnya |
| [ROADMAP.md](docs/ROADMAP.md) | Rencana jangka pendek dan panjang |

---

## Struktur Repositori

```
.
├── Cargo.toml                  # Workspace + biner root `nusachain`
├── src/main.rs                 # CLI, bootstrap, graceful shutdown
├── crates/
│   ├── nusachain-core/         # Aturan konsensus, tanpa I/O
│   ├── nusachain-storage/      # Persistensi redb
│   ├── nusachain-node/         # Runtime, faucet, penambang
│   └── nusachain-api/          # Axum, DTO, WebSocket, aset statis
├── apps/nusachain-web/         # Leptos + Trunk + CSS
│   ├── src/                    # api, format, komponen, halaman
│   ├── styles/                 # dasar, tata-letak, komponen
│   └── public/                 # ikon & favicon
├── docs/                       # Dokumentasi teknis (Bahasa Indonesia)
├── screenshots/                # Tangkapan layar asli
└── .github/workflows/          # CI: fmt, clippy, test, build, wasm
```

---

## Keamanan

- Kunci privat dompet **tidak pernah** meninggalkan peramban. Yang dikirim ke node hanya
  transaksi yang sudah ditandatangani.
- Tidak ada endpoint admin tanpa autentikasi. Penambangan dan faucet dibatasi laju.
- Node secara bawaan hanya mengikat `127.0.0.1`.
- Basis data dan kunci penambang pengembangan dikecualikan dari Git melalui `.gitignore`.

Laporan kerentanan: buka *issue* bertanda `security` atau hubungi pemelihara secara
langsung. Jangan sertakan kunci privat dalam laporan apa pun.

Rincian model ancaman ada di [docs/KEAMANAN.md](docs/KEAMANAN.md).

---

## Berkontribusi

1. Buat cabang dari `main`.
2. Jaga agar `cargo fmt`, `cargo clippy -D warnings`, dan `cargo test` tetap bersih.
3. Gunakan **Conventional Commits** (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`).
4. Tulis penamaan, komentar, dan pesan galat dalam Bahasa Indonesia.

Panduan lengkap: [docs/PANDUAN_PENGEMBANGAN.md](docs/PANDUAN_PENGEMBANGAN.md).

---

## Lisensi

Dirilis di bawah [MIT License](LICENSE).

---

<div align="center">
<sub>

**NusaChain** — dibangun sebagai proyek pembelajaran.
Token NUSA tidak memiliki nilai ekonomi. Jangan gunakan untuk menyimpan nilai nyata.

</sub>
</div>
