# ARCHITECTURE.md: Arsitektur Sistem & Architectural Decision Records (NusaChain)

Dokumen ini merangkum arsitektur tingkat tinggi dan seluruh keputusan desain arsitektural (*Architectural Decision Records / ADR*) untuk **NusaChain**.

---

## 1. Diagram Arsitektur Berlapis (Layered Architecture)

```mermaid
graph TD
    subgraph Antarmuka Pengguna & Jaringan
        Web["Web Explorer / Dashboard (HTML5/CSS3/Vanilla JS)"]
        CLI["Antarmuka Baris Perintah (CLI Runner)"]
        RPC["REST API Server (Axum / Tokio)"]
    end

    subgraph Lapisan Logika Bisnis & Konsensus
        Mempool["Antrean Transaksi (Mempool)"]
        Konsensus["Mesin Bukti Kerja (Proof of Work)"]
        MesinStatus["Mesin Status Buku Besar (State Machine)"]
    end

    subgraph Lapisan Inti Data & Kriptografi
        StrukturBlok["Struktur Blok & Rantai (Blok, Header, RantaiBlok)"]
        DompetKripto["Dompet & Tanda Tangan Kriptografi (Ed25519)"]
        HashKanonikal["Fungsi Hash Deterministik (SHA-256)"]
    end

    Web --> RPC
    CLI --> RPC
    RPC --> Mempool
    RPC --> Konsensus
    RPC --> MesinStatus
    Mempool --> Konsensus
    Konsensus --> StrukturBlok
    MesinStatus --> DompetKripto
    StrukturBlok --> HashKanonikal
```

---

## 2. Architectural Decision Records (ADR)

### ADR-001: Pemilihan Bahasa Pemrograman Rust
* **Status**: Diterima (*Accepted*)
* **Konteks**: Diperlukan sistem blockchain yang aman terhadap kebocoran memori (*memory-safety*), tidak mengalami jeda tak terduga akibat *Garbage Collector*, dan memiliki performa komputasi tinggi untuk proses hashing dan kriptografi.
* **Keputusan**: Menggunakan **Rust 2021 Edition**.
* **Konsekuensi**: 
  - Kecepatan eksekusi setara C/C++.
  - Keamanan konkurensi terjamin saat melayani multi-utas penambangan dan API secara bersamaan.
  - Kompilasi yang ketat mencegah *null pointer exception* dan *race condition*.

---

### ADR-002: Model Buku Besar - Model Berbasis Akun (*Account-Based Model*)
* **Status**: Diterima (*Accepted*)
* **Konteks**: Terdapat dua paradigma utama pencatatan saldo pada blockchain: UTXO (*Unspent Transaction Output* seperti Bitcoin) dan Model Akun (*Account-based* seperti Ethereum).
* **Keputusan**: Menggunakan **Model Akun dengan Nonce**.
* **Rasional**:
  - Saldo setiap alamat langsung direpresentasikan sebagai pemetaan `Map<Alamat, SaldoAkun>`.
  - Lebih intuitif untuk dipelajari dan diimplementasikan pada visualisasi dashboard.
  - Nonce transaksi digunakan untuk mencegah serangan pengulangan (*replay attack*).

---

### ADR-003: Algoritma Konsensus - Proof of Work (SHA-256)
* **Status**: Diterima (*Accepted*)
* **Konteks**: Sistem membutuhkan mekanisme konsensus tanpa izin (*permissionless*) yang mudah diverifikasi secara matematis.
* **Keputusan**: Mengimplementasikan **Proof of Work (PoW)** berbasis SHA-256.
* **Mekanisme**:
  - Penambang mencari nilai integer `nonce` sedemikian rupa sehingga `SHA-256(HeaderBlok)` menghasilkan nilai hash heksadesimal yang diawali oleh sejumlah $N$ karakter nol (ditentukan oleh `tingkat_kesulitan`).
  - Verifikasi blok membutuhkan waktu konstan $O(1)$, sedangkan pencarian blok membutuhkan waktu $O(2^k)$.

---

### ADR-004: Kriptografi Asimetris - Ed25519 (Edwards-curve Digital Signature Algorithm)
* **Status**: Diterima (*Accepted*)
* **Konteks**: Transaksi membutuhkan tanda tangan digital yang sangat cepat diverifikasi dan memiliki ukuran kunci yang ringkas.
* **Keputusan**: Menggunakan **Ed25519** melalui pustaka `ed25519-dalek`.
* **Karakteristik**:
  - Ukuran Kunci Publik: 32 bytes (64 karakter heksadesimal).
  - Ukuran Tanda Tangan: 64 bytes (128 karakter heksadesimal).
  - Sangat tahan terhadap serangan *side-channel*.

---

### ADR-005: Serialisasi Kanonikal Deterministik
* **Status**: Diterima (*Accepted*)
* **Konteks**: Perbedaan format urutan field atau spasi pada JSON dapat menghasilkan hash yang berbeda pada data yang sama.
* **Keputusan**: Menetapkan aturan urutan penggabungan byte (*byte concatenation*) tetap dan serialisasi kanonikal untuk setiap objek sebelum di-hash (didefinisikan secara rinci pada `SCHEMAS.md`).

---

## 3. Komponen Utama Sistem

| Komponen | Berkas Sumber | Tanggung Jawab Utama |
| :--- | :--- | :--- |
| **Kripto** | `src/kripto/mod.rs` | SHA-256 hashing, konversi heksadesimal, utilitas byte. |
| **Blok** | `src/blok.rs` | Definisi `Blok`, `HeaderBlok`, perhitungan hash, pembuatan Genesis Block. |
| **Rantai** | `src/rantai.rs` | Rantai data `RantaiBlok`, validasi integritas, penambahan blok baru. |
| **Konsensus** | `src/konsensus.rs` | Mesin penambang (*Miner*), bukti kerja, verifikasi kesulitan. |
| **Transaksi** | `src/transaksi.rs` | Struktur data `Transaksi`, transaksi hadiah (*Coinbase*), validasi format. |
| **Status** | `src/status.rs` | `StatusBukuBesar`, mutasi saldo akun, validasi transisi status. |
| **Dompet** | `src/dompet.rs` | Pasangan kunci Ed25519, pembuatan alamat dompet, penandatanganan transaksi. |
| **Server API** | `src/api.rs` | Endpoint HTTP REST / Axum untuk komunikasi eksternal & Web Explorer. |
| **Aplikasi Utama** | `src/main.rs` | Titik masuk aplikasi (*Entrypoint*), orkestrasi node, dan CLI interaktif. |
