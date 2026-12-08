# Riwayat Perubahan

Seluruh perubahan penting pada proyek ini dicatat di berkas ini.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/)
dan proyek ini memakai [Semantic Versioning](https://semver.org/lang/id/).

---

## [0.2.1] — 2026-12-08

Rilis tambalan ini hanya menyentuh aset merek dan cara penampilannya. Tidak ada
perubahan pada protokol, penyimpanan, maupun API.

### Diperbaiki

- **Logo tampil buram di halaman Tentang.** Penyebabnya ukuran tampil yang
  terlalu kecil: berkas 1219 px diperkecil menjadi 300 px di dalam panel selebar
  800 px, sehingga seluruh detail tenggelam. Logo kini dirender 520 px dari
  berkas 1040 px (tepat 2x), panel mengikuti lebar logo, dan posisinya tetap di
  tengah.
- **Kotak samar di belakang logo.** Latar berkas logo bukan hitam murni,
  sehingga muncul persegi yang lebih terang di atas panel `#000`. Panggung kini
  memakai gradien gelap dan gambar dilebur dengan `mix-blend-mode: screen`.
- **Ikon sidebar tidak terbaca pada 26 px.** Ikon dibuat ulang dari monogram
  pada resolusi asli, dilatarbelakangi transparan, dan ditampilkan 32 px.
- **Aset merek dibangun ulang dari berkas sumber 1536x1024.** Kanal alpha pada
  berkas sumber ternyata rusak (nilai melompat antara 0 dan 250, disertai bercak
  gelap di sudut), jadi gambar dikomposit ke hitam lebih dulu lalu dipotong dari
  hasil komposit.
- **Seluruh tangkapan layar diambil ulang** dengan aset yang sudah benar.

### Diubah

- Logo pada README diperbesar dari 440 px menjadi 620 px.
- Versi crate dinaikkan dari `0.2.0` menjadi `0.2.1`.

---

## [0.2.0] — 2026-12-08

Rilis ini menulis ulang mesin dari satu crate menjadi workspace lima crate,
memperbaiki cacat konsensus yang mendasar, dan mengganti antarmuka lama dengan
penjelajah berbasis Leptos.

### Ditambahkan

- **Workspace Cargo** dengan pemisahan `core`, `storage`, `node`, `api`, dan
  aplikasi web. `nusachain-core` tidak bergantung pada I/O apa pun.
- **Encoding biner kanonikal berversi** (`encoding.rs`): magic 4 byte, versi 1
  byte, little-endian, string berprefiks `u32`. Hash blok dan transaksi kini
  deterministik dan bebas ambiguitas.
- **Pohon Merkle dengan pemisahan domain** (prefiks `0x00` daun, `0x01` simpul)
  beserta **bukti inklusi** dan endpoint `GET /api/v1/blok/:tinggi/bukti/:posisi`.
- **Penyimpanan persisten** berbasis redb dengan versi skema, indeks turunan, dan
  perintah `--bangun-ulang-indeks`.
- **Retarget kesulitan** setiap 6 blok, dijepit pada rentang `[2, 6]`.
- **Penambangan yang bisa dibatalkan** lewat `AtomicBool`, dijalankan di
  `spawn_blocking` sehingga tidak memblokir runtime.
- **Pemilihan rantai** berdasarkan kerja kumulatif `u128`.
- **Kebijakan mempool**: biaya minimum, kapasitas 4.096, umur 1 jam, pengusiran
  entri berbiaya terendah, pemilihan yang menghormati urutan nonce.
- **Dompet non-kustodial di peramban**: pembuatan kunci Ed25519, penandatanganan
  lokal, ekspor kunci, klaim faucet, dan pengiriman transfer.
- **API `/api/v1`** lengkap dengan amplop seragam, paginasi, skema galat stabil,
  pembatas laju token bucket, batas body 256 KiB, dan spesifikasi OpenAPI.
- **WebSocket realtime** dengan heartbeat 25 detik, batas 256 koneksi, dan
  penanganan pelanggan lambat.
- **Penjelajah Leptos 0.8**: dasbor, daftar blok, detail blok, daftar transaksi,
  detail transaksi, detail akun, dompet, portal pengembang, statistik node,
  halaman tentang, dan 404.
- **Tema gelap dan terang** dengan penyimpanan preferensi, palet perintah
  (`Ctrl+K`), tabel dengan paginasi, skeleton, keadaan kosong, dan toast.
- **Logo resmi** pada sidebar, halaman tentang, dan README.
- **Dokumentasi teknis** dalam Bahasa Indonesia: arsitektur, konsensus,
  transaksi, penyimpanan, API, dompet, keamanan, pengembangan, deployment,
  troubleshooting, dan peta jalan.
- **CI GitHub Actions**: format, clippy, pengujian, build rilis, dan build wasm.
- **Docker** dan `docker-compose` untuk menjalankan node dalam kontainer.

### Diperbaiki

- **Hash tidak lagi dihitung dari JSON.** Versi sebelumnya menyusun preimage
  dengan `format!`, sehingga urutan field dan format angka ikut memengaruhi hash.
- **Akar Merkle kini benar-benar pohon Merkle.** Versi sebelumnya hanya
  menggabungkan hash transaksi secara berurutan.
- **Biaya transaksi tidak lagi hangus.** Coinbase membayar
  `hadiah_pada_tinggi(tinggi) + total_biaya`, dan blok yang melebihinya ditolak.
- **Aritmatika token memakai operasi yang diperiksa.** `saturating_*` diganti
  `checked_*` dengan galat `AritmatikaTidakValid`.
- **Penambangan tidak lagi memblokir runtime.** Loop PoW berjalan di
  `spawn_blocking` dengan pemeriksaan pembatalan setiap 4.096 iterasi.
- **Penambangan tidak lagi menahan kunci tulis.** Pekerjaan disiapkan di bawah
  kunci baca, dilepas, lalu hasilnya dikomit dengan kunci tulis singkat.
- **State tidak bisa setengah terapkan.** `terapkan_blok` bekerja pada salinan
  dan hanya mengganti state asli bila seluruh transaksi berhasil.
- **String ajaib `"COINBASE"` diganti** dengan enum `JenisTransaksi`.
- **Faucet tidak lagi tertahan di mempool.** Transaksi penerbitan tidak lagi
  diperiksa urutan nonce-nya.
- **Dua klaim faucet tidak lagi saling menolak.** Pemeriksaan nonce ganda
  dilewati untuk transaksi penerbitan yang sama-sama memakai pengirim kosong.
- **Hadiah penambang dan faucet kini punya pembeda unik.** Sebelumnya seluruh
  transaksi penerbitan identik byte-per-byte, sehingga hash-nya sama dan indeks
  transaksi hanya menyimpan satu catatan untuk banyak blok. `nonce` pada
  transaksi penerbitan sekarang berisi tinggi blok (hadiah) atau stempel waktu
  klaim (faucet).
- **Daftar transaksi tidak lagi menampilkan baris berulang.** Iterasi mundur
  pada tabel urutan redb diganti buffer melingkar, sehingga paginasi
  mengembalikan catatan yang benar-benar berbeda.
- **Rata-rata waktu blok tidak lagi memakai genesis** sebagai titik awal,
  sehingga tidak lagi menghasilkan angka puluhan juta detik.
- **Label jam grafik aktivitas memakai waktu lokal** peramban, bukan UTC.
- **Aset web (ikon, logo, favicon) kini tersaji di akar** lewat
  `data-target-path` pada Trunk, tidak lagi jatuh ke fallback SPA.
- **Batas laju pada portal pengembang dibaca dari node**, bukan angka tetap yang
  keliru.
- **Kolom tabel tidak lagi terpotong** atau bergeser dari header-nya.

### Diubah

- Versi crate dinaikkan dari `0.1.0` menjadi `0.2.0`.
- Frontend diganti sepenuhnya dari HTML/CSS/JavaScript menjadi **Leptos 0.8**
  yang dikompilasi ke WebAssembly.
- Nama biner tetap `nusachain`; struktur internal memakai penamaan Bahasa
  Indonesia.
- Konfigurasi dipusatkan pada variabel lingkungan dengan awalan `NUSACHAIN_`.

### Dihapus

- Berkas frontend lama: `static/app.js`, `static/index.html`, `static/style.css`.
- Modul lama di `src/`: `api.rs`, `blok.rs`, `dompet.rs`, `galat.rs`,
  `konsensus.rs`, `kripto/`, `lib.rs`, `mempool.rs`, `rantai.rs`, `status.rs`,
  `transaksi.rs` — logikanya dipindahkan ke crate `nusachain-core`.
- Berkas spesifikasi lama yang sudah tidak relevan: `AGENT_SPEC.md`,
  `ARCHITECTURE.md`, `SCHEMAS.md`, `STATE_MACHINE.md`, `PROGRESS.md`,
  `DOKUMENTASI.md`, `CLAUDE.md`, `.cursorrules`, `.windsurfrules`.
- Skrip PowerShell lama di `scripts/`.
- Tangkapan layar lama `docs/WebApp.png`.

### Catatan kompatibilitas

**Encoding berubah, sehingga rantai versi 0.1.0 tidak kompatibel.** Basis data
lama harus dihapus dengan `--reset`. Ini disengaja: mempertahankan format lama
berarti mempertahankan cacat konsensus.

### Keterbatasan yang diketahui

- Node berjalan tunggal; sinkronisasi peer-to-peer belum ada.
- Kunci privat disimpan tanpa enkripsi di `localStorage`.
- Alamat tidak memiliki checksum.
- Tidak ada *chain ID* pada preimage tanda tangan.
- Belum ada audit keamanan eksternal.
- `KESULITAN_MAKSIMUM = 6` terlalu rendah untuk jaringan bernilai nyata.

---

## [0.1.0] — 2025-08-21

Versi awal.

### Ditambahkan

- Rantai blok dengan Proof-of-Work dan verifikasi kesulitan tetap.
- Transaksi transfer dengan tanda tangan Ed25519.
- Buku besar berbasis akun dengan pemeriksaan saldo.
- Mempool sederhana di memori.
- API HTTP dengan Axum.
- Antarmuka penjelajah berbasis HTML, CSS, dan JavaScript biasa.
- Pengujian vektor deterministik dan uji serangan kriptografis.

### Keterbatasan

- Hash dihitung dari string hasil `format!`.
- "Akar Merkle" hanya penggabungan hash.
- Biaya transaksi hangus.
- Tidak ada penyimpanan; state hilang saat proses berhenti.
- Penambangan memblokir runtime asinkron.
- Tidak ada penyesuaian kesulitan.
