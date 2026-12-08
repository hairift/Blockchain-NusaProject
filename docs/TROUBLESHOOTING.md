# Troubleshooting

Gejala yang sering muncul, penyebabnya, dan cara memperbaikinya.

---

## Build

### `error: target 'wasm32-unknown-unknown' not found`

Target wasm belum dipasang.

```bash
rustup target add wasm32-unknown-unknown
```

### `error: no such command: trunk`

```bash
cargo install trunk --locked
```

Bila lambat, unduh biner rilis dari halaman GitHub Trunk dan taruh di `~/.cargo/bin`.

### `trunk build` gagal saat mengunduh `wasm-opt`

Trunk mengunduh Binaryen saat build pertama. Bila jaringan membatasi:

```bash
# Pasang Binaryen lewat npm, lalu arahkan Trunk ke binernya
npm i -g binaryen
TRUNK_TOOLS_WASM_OPT="$(which wasm-opt)" trunk build --release
```

Alternatif: hapus `data-wasm-opt="z"` dari `index.html` untuk melewati optimasi.

### Build rilis sangat lambat

Normal. `lto = "thin"` dan `codegen-units = 1` memperlambat build pertama
(8–12 menit) demi biner yang lebih kecil dan cepat. Build berikutnya hanya
mengompilasi crate yang berubah.

### `error[E0463]: can't find crate for 'std'` pada target wasm

Rantai perkakas Rust tidak lengkap untuk target tersebut. Jalankan:

```bash
rustup target remove wasm32-unknown-unknown
rustup target add wasm32-unknown-unknown
```

---

## Menjalankan Node

### Port sudah dipakai

Node otomatis mencoba 20 port berikutnya dan mencetak port yang dipakai:

```
Port 3000 tidak tersedia, memakai 3001.
```

Bila ingin port tertentu, hentikan proses yang memakai port itu:

```bash
# Linux/macOS
lsof -i :3000

# Windows
netstat -ano | findstr :3000
taskkill /PID <pid> /F
```

### Halaman web menampilkan "Antarmuka web belum dibangun"

Direktori `dist/` tidak ditemukan. Bangun dulu:

```bash
cd apps/nusachain-web && trunk build --release
```

Atau arahkan node ke lokasi lain:

```bash
NUSACHAIN_WEB_DIST=/path/ke/dist ./target/release/nusachain
```

### Halaman kosong, konsol peramban menampilkan galat MIME

Aset dirujuk dari `/` tetapi hasil build menaruhnya di `/public/`. Pastikan
`index.html` memakai `data-target-path="."` pada `copy-dir`:

```html
<link data-trunk rel="copy-dir" href="public" data-target-path="." />
```

### Ikon atau logo tidak muncul

Sama seperti di atas. Periksa juga bahwa berkasnya benar-benar ada:

```bash
curl -I http://127.0.0.1:3000/ikon-nusachain.png
# Harus: content-type: image/png
```

Bila `content-type: text/html`, permintaan jatuh ke fallback SPA — artinya berkas
tidak ada di `dist/`.

### Status "Realtime terputus" terus-menerus

1. Periksa node masih hidup: `curl http://127.0.0.1:3000/api/v1/health`.
2. Bila di belakang proxy, pastikan header `Upgrade` dan `Connection` diteruskan
   pada `/api/v1/ws`.
3. Antarmuka menyambung ulang otomatis dengan jeda yang meningkat. Tidak perlu
   memuat ulang halaman.

---

## Rantai dan Transaksi

### `SALDO_TIDAK_CUKUP` padahal saldo terlihat ada

Saldo di layar berasal dari state yang sudah dikonfirmasi. Bila ada transaksi
tertunda di mempool, saldo efektif lebih kecil. Periksa:

```bash
curl -s http://127.0.0.1:3000/api/v1/mempool | jq '.data.jumlah'
```

### `NONCE_TIDAK_BERURUTAN`

Nonce harus `nonce_terakhir + 1`. Penyebab umum:

- Dua transaksi dikirim cepat dan tab ditutup, sehingga penghitung transaksi
  tertunda hilang.
- Transaksi sebelumnya ditolak, tetapi dompet sudah menaikkan nonce lokal.

Perbaikan: muat ulang halaman Dompet agar nonce dibaca ulang dari node, lalu
kirim satu transaksi saja.

### `BIAYA_TERLALU_RENDAH`

Biaya minimum adalah `10.000` unit = `0,0001 NUSA`. Isi kolom biaya dengan
`0,0001` atau lebih.

### `FAUCET_TERLALU_SERING`

Jeda 60 detik per alamat. Tunggu sesuai `sisa_detik` pada pesan galat.

### Faucet berhasil tetapi saldo tetap 0

Transaksi faucet sudah masuk mempool, tetapi belum masuk blok. Tunggu satu blok
(sekitar 12 detik) atau tambang manual:

```bash
curl -X POST http://127.0.0.1:3000/api/v1/tambang \
  -H 'content-type: application/json' -d '{}'
```

### Blok tidak bertambah

1. Periksa penambang otomatis: `curl -s http://127.0.0.1:3000/api/v1/jaringan | jq '.data.penambangan_otomatis'`.
2. Bila `false`, nyalakan lewat `POST /api/v1/penambangan-otomatis {"aktif":true}`.
3. Bila node dijalankan dengan `--tanpa-penambang`, blok hanya bertambah saat
   diminta lewat `POST /api/v1/tambang`.
4. Periksa log: `RUST_LOG=nusachain=debug`.

### `SEDANG_MENAMBANG`

Permintaan tambang manual bentrok dengan penambang otomatis. Matikan otomatis
lebih dulu, atau tunggu proses selesai.

### Rata-rata waktu blok tidak masuk akal

Blok genesis memakai stempel waktu tetap, sehingga tidak pernah dipakai sebagai
titik awal perhitungan. Bila nilainya `null`, rantai belum punya cukup blok
(minimal tiga). Bila nilainya besar, kemungkinan node berhenti lama lalu
dinyalakan kembali — rata-rata akan kembali normal setelah beberapa blok baru.

### Saldo atau riwayat tidak konsisten

Bangun ulang indeks:

```bash
cargo run --release -- --bangun-ulang-indeks
```

Tabel `blok` otomatis tidak disentuh, jadi operasi ini aman.

---

## Penyimpanan

### `GALAT_PENYIMPANAN` saat start

Penyebab umum:

- Berkas basis data rusak (proses dimatikan paksa saat menulis).
- Berkas dikunci proses lain yang masih berjalan.
- Versi skema lebih baru daripada biner yang dipakai.

Periksa log. Bila memungkinkan, pulihkan dari backup. Bila tidak, mulai ulang:

```bash
cargo run --release -- --reset
```

**Ini menghapus seluruh riwayat.**

### `versi skema ... tidak dikenal`

Basis data ditulis oleh biner yang lebih baru. Perbarui biner, atau jalankan
`--reset` bila data lama tidak diperlukan.

### Basis data tumbuh terus

Belum ada pruning; seluruh riwayat disimpan. Untuk testnet, `--reset` berkala
sudah cukup.

---

## Antarmuka

### Tema tidak berubah

Tema disimpan di `localStorage["nusachain-tema"]`. Bila penyimpanan diblokir
(mode privat ketat), pilihan tidak bertahan antar sesi tetapi tombol tetap
berfungsi dalam sesi berjalan.

### Dompet hilang setelah membersihkan data peramban

Kunci privat hanya ada di `localStorage`. Tanpa cadangan, dana tidak bisa
diakses. Selalu catat kunci lewat tombol **Tampilkan kunci** sebelum membersihkan
data.

### Tabel terpotong di layar kecil

Tabel memakai gulir horizontal pada layar sempit. Bila tetap terpotong, periksa
bahwa wadahnya memakai `.tabel-wadah` dengan `overflow-x: auto`.

### Angka tampil aneh (mis. `88,197`)

Pemisah desimal Bahasa Indonesia adalah koma. `88,197` berarti 88 koma 197 NUSA,
bukan delapan puluh delapan ribu.

---

## Pengujian

### Pengujian gagal hanya di CI

Biasanya karena:

- Perbedaan versi Rust (CI memakai *stable* terbaru; `rust-version` di
  `Cargo.toml` adalah minimum).
- Pengujian yang bergantung waktu sistem. Pengujian konsensus seharusnya selalu
  menerima `sekarang` sebagai parameter, bukan membaca jam.
- Perbedaan pemisah path Windows/Linux.

### `cargo clippy` gagal dengan `-D warnings`

Clippy memperlakukan peringatan sebagai galat. Jalankan tanpa `-D warnings` untuk
melihat semua saran, perbaiki, lalu ulangi.

---

## Masih Bermasalah?

Sertakan informasi berikut saat melaporkan masalah:

1. Versi Rust: `rustc --version`
2. Versi node: `curl -s http://127.0.0.1:3000/api/v1/health`
3. Log dengan `RUST_LOG=nusachain=debug`
4. Langkah reproduksi

**Jangan sertakan kunci privat** dalam laporan apa pun.
