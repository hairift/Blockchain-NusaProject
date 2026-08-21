# Dokumentasi Lengkap Sistem Blockchain: NusaChain (NusaProject)

Selamat datang di dokumentasi resmi **NusaChain**, sebuah implementasi blockchain mandiri (*standalone*), deterministik, dan berkinerja tinggi yang ditulis dari nol menggunakan bahasa pemrograman **Rust**.

Dokumentasi ini disusun secara sistematis agar mudah dipelajari oleh siapa saja yang ingin memahami cara kerja blockchain dari level paling mendasar hingga arsitektur jaringan terdistribusi.

---

## Daftar Isi
1. [Pengantar & Konsep Dasar Blockchain](#1-pengantar--konsep-dasar-blockchain)
2. [Arsitektur Sistem & Komponen](#2-arsitektur-sistem--komponen)
3. [Format Data & Struktur Blok](#3-format-data--struktur-blok)
4. [Mekanisme Konsensus Proof of Work](#4-mekanisme-konsensus-proof-of-work)
5. [Transaksi, Kriptografi Kunci & Tanda Tangan](#5-transaksi-kriptografi-kunci--tanda-tangan)
6. [Mesin Status Buku Besar (Ledger State)](#6-mesin-status-buku-besar-ledger-state)
7. [REST API Node & Web Visualizer](#7-rest-api-node--web-visualizer)
8. [Panduan Instalasi & Pengoperasian](#8-panduan-instalasi--pengoperasian)
9. [Standar Penulisan & Konvensi Kode](#9-standar-penulisan--konvensi-kode)

---

## 1. Pengantar & Konsep Dasar Blockchain

Blockchain adalah buku besar digital (*ledger*) yang mencatat data dalam kumpulan yang disebut **Blok**. Blok-blok ini saling terhubung secara berurutan menggunakan **kriptografi hash**.

### Karakteristik Kunci:
1. **Imutabilitas (Kekekalan Data)**: Setiap blok menyimpan hash dari blok sebelumnya. Jika ada data di blok masa lalu yang diubah, nilai hash-nya akan berubah drastis, sehingga memutuskan seluruh rantai berikutnya (*tamper-evident*).
2. **Desentralisasi & Konsensus**: Tidak ada satu pihak pun yang dapat memalsukan status buku besar tanpa melalui proses pembuktian kerja (*Proof of Work*).
3. **Keterbukaan & Verifikasi Mandiri**: Siapa pun dapat menjalankan node dan memverifikasi integritas seluruh rantai dari blok pertama (Genesis) hingga blok terkini.

---

## 2. Arsitektur Sistem & Komponen

Sistem NusaChain dibagi menjadi modul-modul yang saling independen (*Separation of Concerns*):

```mermaid
graph TD
    subgraph Antarmuka Pengguna
        Web["Web Explorer (HTML/CSS/JS)"]
        CLI["CLI Command Line"]
    end

    subgraph Node Server (Asinkron)
        API["Axum HTTP Server"]
        Mempool["Antrean Transaksi (Mempool)"]
    end

    subgraph Mesin Inti Blockchain
        Konsensus["Penambang (Proof of Work)"]
        Status["Mesin Status (State Ledger)"]
        Rantai["Rantai Blok (Blockchain)"]
        Kripto["Kriptografi (SHA-256 & Ed25519)"]
    end

    Web --> API
    CLI --> API
    API --> Mempool
    API --> Status
    API --> Rantai
    Mempool --> Konsensus
    Konsensus --> Rantai
    Konsensus --> Status
    Rantai --> Kripto
```

---

## 3. Format Data & Struktur Blok

Setiap blok dalam NusaChain tersusun atas dua bagian: **Header** (metadata) dan **Daftar Transaksi**.

### 3.1 Blok Genesis (Blok Pertama)
Blok ke-0 yang menjadi fondasi rantai:
- `indeks`: 0
- `hash_sebelumnya`: `0000000000000000000000000000000000000000000000000000000000000000` (64 karakter nol)
- `data_transaksi`: Transaksi inisialisasi awal (*Genesis Premine* atau pesan selamat datang).

---

## 4. Mekanisme Konsensus Proof of Work

Penambang (*Miner*) bersaing mencari angka rahasia `nonce` sedemikian rupa sehingga:

$$\text{SHA-256}(\text{HeaderBlok}) \text{ diawali dengan } N \text{ buah angka } 0$$

Di mana $N$ adalah `tingkat_kesulitan` (*Difficulty Target*).

---

## 5. Transaksi, Kriptografi Kunci & Tanda Tangan

NusaChain menggunakan kriptografi kurva eliptis **Ed25519**:
- **Kunci Privat (*Private Key*)**: Kunci rahasia 32-byte untuk menandatangani transaksi.
- **Kunci Publik (*Public Key*)**: Kunci publik 32-byte yang dibagikan secara terbuka.
- **Alamat Dompet (*Wallet Address*)**: Representasi heksadesimal dari kunci publik.

---

## 6. Mesin Status Buku Besar (Ledger State)

Status buku besar mencatat saldo dan nonce dari setiap akun:
- **Nonce Akun**: Melacak nomor urut transaksi yang telah diproses untuk mencegah serangan pengulangan (*replay attack*).
- **Saldo**: Jumlah koin Nusa yang dapat dibelanjakan.

---

## 7. REST API Node & Web Visualizer

Node dilengkapi dengan Web Explorer interaktif modern yang dapat diakses langsung melalui browser di `http://127.0.0.1:3000`:

![Antarmuka NusaChain Web Explorer](docs/WebApp.png)

Node menyediakan antarmuka REST API:
- `GET /api/rantai` : Mengambil daftar seluruh blok.
- `GET /api/saldo/:alamat` : Memeriksa saldo dan nonce akun.
- `POST /api/transaksi/kirim` : Mengirim transaksi baru ke mempool.
- `POST /api/tambang` : Menambang transaksi yang ada di mempool menjadi blok baru.
- `POST /api/dompet/baru` : Menghasilkan pasangan kunci dompet baru.

---

## 8. Panduan Instalasi & Pengoperasian

### Prasyarat
- Rust Toolchain (`rustc` dan `cargo` versi 1.75 atau lebih baru).

### Menjalankan Node
```powershell
# Menjalankan aplikasi node
cargo run

# Menjalankan seluruh rangkaian pengujian
cargo test

# Menjalankan linter kode
cargo clippy
```

---

## 9. Standar Penulisan & Konvensi Kode

Seluruh kode sumber ditulis dengan prinsip:
- **100% Bahasa Indonesia** untuk nama variabel, fungsi, struct, dan komentar.
- **Clean Code & Idiomatic Rust** tanpa penggunaan `unwrap()` yang tidak aman.
- Penanganan galat terstruktur melalui `GalatBlockchain`.
