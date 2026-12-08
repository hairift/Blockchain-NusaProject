# Arsitektur NusaChain

Dokumen ini menjelaskan bagaimana NusaChain disusun, mengapa batas antar modul
diletakkan di tempat tertentu, dan keputusan apa yang sengaja diambil (beserta
konsekuensinya).

---

## 1. Prinsip Dasar

Tiga aturan yang menentukan hampir semua keputusan desain:

1. **Aturan konsensus harus bisa diuji tanpa I/O.** `nusachain-core` tidak
   mengenal HTTP, disk, waktu sistem, maupun variabel lingkungan. Semua
   ketergantungan pada dunia luar masuk lewat parameter.
2. **Satu sumber kebenaran.** Tabel `blok` adalah kebenaran. Semua tabel lain
   (transaksi, akun, alamat, mempool) adalah turunan yang bisa dibuang dan
   dibangun ulang kapan saja.
3. **Encoding adalah bagian dari protokol.** Hash tidak dihitung dari struktur
   di memori, tetapi dari byte yang dihasilkan encoder versi tertentu.

Konsekuensi aturan ketiga: mengubah cara `Blok` diserialisasi berarti mengubah
protokol. Karena itu encoder diberi nomor versi dan byte magic.

---

## 2. Peta Crate

```
nusachain (biner)                 CLI, bootstrap, graceful shutdown
   └── nusachain-api              HTTP, WebSocket, aset statis
         └── nusachain-node      Runtime, faucet, penambang
               └── nusachain-storage   redb
                     └── nusachain-core

apps/nusachain-web (wasm)         Leptos CSR
   └── nusachain-core             hanya untuk encoding + tanda tangan
```

Panah berarti "bergantung pada". Tidak ada dependensi balik. `nusachain-core`
tidak bergantung pada crate lain di workspace ini.

### `nusachain-core`

Inti protokol. Isi modul:

| Modul | Tanggung jawab |
| --- | --- |
| `konstanta` | Parameter protokol: unit token, hadiah blok, jarak retarget, batas mempool |
| `galat` | Satu enum `GalatBlockchain` untuk semua kegagalan domain |
| `encoding` | Encoder/decoder biner kanonik berverssi |
| `kripto` | SHA-256, akar Merkle, bukti inklusi Merkle |
| `transaksi` | Struktur transaksi, jenis, validasi bentuk |
| `blok` | Header, badan, konstruksi blok, verifikasi bukti kerja |
| `rantai` | Urutan blok, validasi struktur, pemilihan rantai terberat |
| `konsensus` | Loop penambangan yang bisa dibatalkan |
| `status` | Buku besar berbasis akun, penerapan blok secara atomik |
| `mempool` | Antrean transaksi dengan kebijakan biaya, umur, kapasitas |
| `dompet` | Pasangan kunci Ed25519, penandatanganan, verifikasi |

Yang **tidak** ada di sini: `std::fs`, `std::net`, `tokio`, `chrono`, `SystemTime`.
Waktu selalu masuk sebagai parameter `sekarang: i64`.

### `nusachain-storage`

Membungkus `redb` (embedded key-value store ACID). Tidak ada logika konsensus di
sini — hanya penyimpanan dan pembacaan kembali. Bila tabel indeks rusak, node
tetap bisa jalan setelah `--bangun-ulang-indeks`.

### `nusachain-node`

Runtime yang menyatukan semuanya: memuat rantai dari disk, memvalidasi ulang,
menjalankan penambang, menyediakan operasi tingkat aplikasi (`kirim_transaksi`,
`klaim_faucet`, `cari`), dan menyiarkan `Peristiwa` ke pelanggan.

### `nusachain-api`

Lapisan HTTP. Menerjemahkan DTO masuk menjadi panggilan runtime, dan
`GalatBlockchain` menjadi status HTTP + kode galat yang stabil. Juga melayani
aset web hasil build Trunk beserta fallback SPA.

### `apps/nusachain-web`

Leptos 0.8 mode CSR (client-side rendering) yang dikompilasi ke WebAssembly.
Bergantung pada `nusachain-core` **hanya** untuk `dompet` dan `encoding`, agar
transaksi yang ditandatangani di peramban memiliki byte yang persis sama dengan
yang diharapkan node.

---

## 3. Alur Data

### 3.1 Menambang blok baru

```
POST /api/v1/tambang
   │
   ├─ api::rute            validasi DTO, pembatasan laju
   ├─ node::runtime        siapkan pekerjaan tambang
   │     ├─ status         hitung hadiah + total biaya dari mempool
   │     ├─ mempool        pilih transaksi (hormati urutan nonce)
   │     └─ blok           susun header, hitung akar Merkle
   ├─ core::konsensus      loop PoW di spawn_blocking, cek AtomicBool
   ├─ node::runtime        komit_blok
   │     ├─ rantai         validasi struktur blok (10 pemeriksaan)
   │     ├─ status         terapkan transaksi, clone-then-commit
   │     ├─ storage        tulis blok + indeks dalam satu transaksi redb
   │     └─ peristiwa      siarkan BlokBaru ke WebSocket
   └─ api::rute            balas Amplop<Blok>
```

Penambangan berjalan di `spawn_blocking` supaya tidak memblokir runtime Tokio.
Pembatalan dilakukan dengan `AtomicBool` yang diperiksa setiap 4.096 iterasi.

### 3.2 Mengirim transaksi

```
Peramban                                  Node
   │  buat Transaksi (nonce dari /akun/:alamat)
   │  tanda tangan Ed25519  ← kunci privat tidak keluar
   │
   ├── POST /api/v1/transaksi ───────────►│ validasi bentuk
   │                                       │ verifikasi tanda tangan
   │                                       │ cek nonce & saldo terhadap state
   │                                       │ masukkan ke mempool
   │◄──────────── Amplop<Transaksi> ───────┤
   │                                       │
   │◄──── WebSocket TransaksiBaru ─────────┤
```

Node **tidak pernah** menerima kunci privat. Ia hanya menerima transaksi yang
sudah ditandatangani, lalu memverifikasi tanda tangan tersebut terhadap alamat
pengirim.

---

## 4. Keputusan Desain

### 4.1 redb, bukan PostgreSQL

Versi sebelumnya menyebut PostgreSQL sebagai rencana. Setelah ditimbang, redb
dipilih untuk versi ini karena:

- **Tanpa dependensi eksternal.** `cargo run` langsung jalan; tidak perlu
  memasang server basis data untuk mencoba proyek.
- **Transaksi ACID dalam satu proses.** Penulisan blok dan indeksnya terjadi
  dalam satu transaksi redb, sehingga tidak mungkin ada blok tersimpan tanpa
  indeksnya.
- **Cocok untuk beban tulis berurutan.** Blockchain menulis blok secara
  append-only dengan kunci menaik; ini pola terbaik untuk B-tree redb.

Konsekuensinya: **tidak bisa multi-node**. Bila nanti sinkronisasi peer
diimplementasikan, PostgreSQL atau basis data terpisah per node menjadi
keharusan. Itu sudah dicatat di [ROADMAP.md](ROADMAP.md).

### 4.2 Encoding biner, bukan JSON

JSON tidak deterministik: urutan kunci bisa berubah, angka bisa diformat berbeda,
dan `serde_json` tidak menjamin representasi byte yang sama antar versi. Karena
hash blok adalah komitmen kriptografis, input-nya harus byte yang pasti.

Lihat [TRANSAKSI.md](TRANSAKSI.md) untuk tata letak byte lengkap.

### 4.3 Hash blok hanya dari header

Header memuat `akar_transaksi`, yaitu komitmen Merkle atas seluruh transaksi.
Menghitung hash dari header saja berarti:

- verifikasi blok tidak perlu membaca seluruh badan blok,
- mengubah satu transaksi otomatis membatalkan hash,
- header berukuran tetap sehingga biaya verifikasi konstan.

### 4.4 Clone-then-commit pada state

`StatusBukuBesar::terapkan_blok` tidak memutasi state secara langsung. Ia bekerja
pada salinan, dan hanya mengganti state asli bila **seluruh** transaksi berhasil
diterapkan. Bila satu transaksi gagal di tengah jalan, state asli tidak tersentuh.

Ini menghilangkan kelas bug paling berbahaya di blockchain: state yang setengah
terapkan.

### 4.5 Hadiah blok = subsidi + biaya

Versi lama membakar biaya transaksi (tidak diberikan ke siapa pun). Sekarang
coinbase membayar `hadiah_pada_tinggi(tinggi) + total_biaya`, dan
`validasi_isi_blok` menolak blok yang coinbase-nya melebihi jumlah itu. Dengan
begitu insentif penambang masuk akal dan suplai tetap terkendali.

### 4.6 Frontend Leptos CSR

CSR dipilih, bukan SSR, karena:

- tidak ada server rendering tambahan yang harus dijalankan,
- aset berupa berkas statis yang bisa dilayani Axum langsung,
- dompet butuh akses `localStorage` dan `crypto` yang hanya ada di peramban.

Konsekuensinya: halaman kosong sesaat sebelum wasm selesai dimuat. Untuk
mengurangi dampaknya, `index.html` memuat CSS dan tema lebih dulu, dan kerangka
tata letak sudah terlihat sebelum data tiba.

---

## 5. Konkurensi

Runtime node menyimpan state di dalam `Arc<RwLock<...>>`:

| Bagian | Jenis kunci | Alasan |
| --- | --- | --- |
| `RantaiBlok` | `RwLock` | Dibaca jauh lebih sering daripada ditulis |
| `StatusBukuBesar` | `RwLock` | Sama |
| `Mempool` | `RwLock` | Sama |
| `Penyimpanan` | internal redb | redb menangani konkurensinya sendiri |
| `Faucet` | `Mutex` | Kecil, ditulis setiap klaim |

Disiplin yang dipegang: **tidak pernah menahan kunci tulis saat menambang**.
Pekerjaan tambang disiapkan di bawah kunci baca, dilepas, baru loop PoW berjalan.
Saat blok selesai, kunci tulis diambil sebentar untuk memvalidasi dan menulis.

---

## 6. Penanganan Galat

Satu enum domain, `GalatBlockchain`, dengan ~24 varian. Setiap varian dipetakan
ke status HTTP di lapisan API:

| Kategori | Status HTTP | Contoh |
| --- | --- | --- |
| Kesalahan klien | 400 | `AlamatTidakValid`, `EncodingTidakValid` |
| Tidak ditemukan | 404 | `BlokTidakDitemukan`, `TransaksiTidakDitemukan` |
| Konflik state | 409 | `NonceTidakBerurutan`, `SaldoTidakCukup` |
| Batas laju | 429 | Dibatasi middleware, bukan enum |
| Kesalahan internal | 500 | `AritmatikaTidakValid`, `Penyimpanan` |

Kode galat berupa string stabil (mis. `NONCE_TIDAK_BERURUT`) sehingga klien bisa
bereaksi tanpa mencocokkan teks pesan.

---

## 7. Yang Belum Ada

Daftar ini penting agar arsitektur tidak dibaca sebagai klaim berlebihan:

- Sinkronisasi peer-to-peer (libp2p sudah dievaluasi, belum diintegrasikan).
- Finalitas probabilistik yang dihitung dan ditampilkan.
- Reorganisasi rantai otomatis saat menerima rantai lebih berat dari jaringan.
- Light client / verifikasi klien tanpa mempercayai node.
- Migrasi skema otomatis (saat ini `VERSI_SKEMA` hanya dicek, belum ada migrator).

Semuanya ada di [ROADMAP.md](ROADMAP.md).
