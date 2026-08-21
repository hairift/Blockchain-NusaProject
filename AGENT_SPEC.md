# AGENT_SPEC.md: Dokumen Spesifikasi Rekayasa & Kontrak Agen AI (NusaChain)

Dokumen ini merupakan panduan utama (*Product Requirements Document*, *Rulebook*, dan *Engineering Contract*) untuk pengembangan proyek blockchain **NusaChain (Blockchain-NusaProject)**. Seluruh asisten AI dan pengembang wajib mematuhi aturan deterministik yang tercantum di sini.

---

## 1. Project Context & Goals

### 1.1 Visi Proyek
Membangun sistem blockchain terdistribusi yang aman, deterministik, berkinerja tinggi, dan edukatif dari nol menggunakan bahasa pemrograman **Rust**. Proyek ini dirancang sebagai standar acuan implementasi blockchain berprinsip *Clean Code* dengan terminologi dan dokumentasi berbahasa Indonesia.

### 1.2 Tujuan Rekayasa
1. **Keamanan & Integritas Kriptografis**: Menggunakan SHA-256 untuk hashing blok dan Ed25519 untuk tanda tangan digital transaksi.
2. **Determinisme Mutlak**: Seluruh komputasi status (*state transition*), serialisasi data, dan kalkulasi hash menghasilkan output identik di seluruh arsitektur mesin.
3. **Keterbacaan & Edukasi Maksimal**: Seluruh nama variabel, *struct*, *enum*, fungsi, dan komentar kode ditulis dalam **100% Bahasa Indonesia**.
4. **Ekosistem Siap Uji**: Dilengkapi REST API node server, antarmuka visual (Web Explorer), simulasi jaringan multi-node, dan suite uji adversarial otomatis.

---

## 2. Deterministic Rulebook (System Boundaries)

### 2.1 Aturan Bahasa & Konvensi Penamaan (Wajib 100% Bahasa Indonesia)
- **Nama Variabel & Fungsi**: `snake_case` Bahasa Indonesia murni.
  - *Contoh yang benar*: `indeks`, `waktu_dibuat`, `hash_sebelumnya`, `tingkat_kesulitan`, `hitung_hash`, `tambah_blok`, `validasi_rantai`.
  - *Dilarang*: `index`, `created_at`, `previous_hash`, `mine_block`.
- **Nama Struct, Enum, & Trait**: `PascalCase` Bahasa Indonesia murni.
  - *Contoh yang benar*: `Blok`, `RantaiBlok`, `Transaksi`, `Dompet`, `StatusBukuBesar`, `GalatBlockchain`.
  - *Dilarang*: `Block`, `Blockchain`, `Transaction`, `Wallet`, `LedgerState`.
- **Komentar Kode (`//` dan `///`)**: 100% Bahasa Indonesia terstruktur, menjelaskan alasan (*rationale*), batas input, dan cara kerja algoritma.

### 2.2 Aturan Clean Code & Idiomatic Rust
- **Zero Raw Panics**: Dilarang keras menggunakan `.unwrap()` atau `panic!()` pada jalur eksekusi produksi. Seluruh penanganan kesalahan wajib menggunakan `Result<T, GalatBlockchain>`.
- **Immutability by Default**: Variabel harus `immutable` kecuali mutasi secara eksplisit dibutuhkan.
- **Separation of Concerns (SoC)**: Pemisahan tegas antar modul:
  - `src/kripto/`: Primitif kriptografi (hash, signature).
  - `src/blok.rs`: Struktur data blok dan validasi header.
  - `src/rantai.rs`: Manajemen rantai dan aturan konsensus.
  - `src/transaksi/`: Struktur transaksi, nonce, dan tanda tangan digital.
  - `src/status/`: State machine buku besar (*ledger state*).
  - `src/dompet/`: Pengelolaan pasangan kunci publik/privat.
  - `src/api/`: Endpoint REST API / RPC node.

---

## 3. Task Breakdown & Step-by-Step Milestones

```mermaid
graph TD
    M1["Milestone 1: Governance & Test Vectors"]
    M2["Milestone 2: Kripto, Blok, & Rantai"]
    M3["Milestone 3: Konsensus Proof-of-Work"]
    M4["Milestone 4: Transaksi & State Machine"]
    M5["Milestone 5: Dompet Ed25519 & Verifikasi Signature"]
    M6["Milestone 6: API Node & Web Explorer"]
    M7["Milestone 7: Uji Adversarial & Multi-Node Harness"]

    M1 --> M2 --> M3 --> M4 --> M5 --> M6 --> M7
```

### Milestone 1: Governance & Test Vectors (Fondasi Tata Kelola)
- Pembuatan `AGENT_SPEC.md`, `ARCHITECTURE.md`, `SCHEMAS.md`, `STATE_MACHINE.md`, `PROGRESS.md`.
- Pembuatan berkas aturan AI (`.cursorrules`, `CLAUDE.md`, `.windsurfrules`).
- Pembuatan `tests/fixtures/test_vectors.json`.

### Milestone 2: Core Blockchain & SHA-256 (`src/kripto/`, `src/blok.rs`, `src/rantai.rs`)
- Implementasi fungsi hashing kanonikal SHA-256.
- Struct `Blok` & `HeaderBlok`.
- Mekanisme pembuatan **Blok Genesis**.
- Struct `RantaiBlok` dan fungsi validasi rantai (`validasi_integritas`).

### Milestone 3: Proof-of-Work Engine (`src/konsensus/`)
- Algoritma penambangan (*mining*) mencari `nonce` yang menghasilkan hash dengan prefiks $N$ nol (`tingkat_kesulitan`).
- Validasi bukti kerja saat menerima blok baru.

### Milestone 4: Transaksi, Mempool, & State Machine (`src/transaksi/`, `src/status/`)
- Struct `Transaksi` (pengirim, penerima, jumlah, biaya_transaksi, nonce, tanda_tangan).
- Transaksi Coinbase (hadiah penambang).
- Struktur `StatusBukuBesar` (Account-based model dengan saldo dan nonce akun).
- Antrean transaksi belum terkonfirmasi (*Mempool*).

### Milestone 5: Dompet Digital & Kriptografi Ed25519 (`src/dompet/`)
- Pembuatan pasangan kunci (Public/Private Key Ed25519).
- Pembuatan alamat dompet kanonikal (*Address string* berbasis heksadesimal).
- Fungsi penandatanganan transaksi (`tanda_tangani_transaksi`) dan verifikasi tanda tangan (`verifikasi_tanda_tangan`).

### Milestone 6: REST API Node & Web Explorer (`src/api/`, `static/`)
- Server HTTP asinkron berbasis `axum` dan `tokio`.
- Endpoints:
  - `GET /api/rantai`: Mengambil seluruh blok.
  - `GET /api/blok/terakhir`: Mengambil blok pucuk (*tip*).
  - `GET /api/saldo/:alamat`: Mengecek saldo akun.
  - `POST /api/transaksi/kirim`: Menerima transaksi baru ke mempool.
  - `POST /api/tambang`: Menambang blok baru dari mempool.
  - `POST /api/dompet/baru`: Membuat dompet baru.
- Web UI Dashboard modern (Block Explorer, Visualisasi Rantai, Simulasi Transaksi).

### Milestone 7: Pengujian Adversarial & Harness Multi-Node
- Suite pengujian serangan manipulasi (*tampering detection*, *double-spending*, *replay attack*, *invalid nonce*).
- Script otomatisasi pengujian konsensus dan multi-node (`scripts/verifikasi_konsensus.ps1`).

---

## 4. Clear Acceptance Criteria (Definisi Selesai / DoD)

Setiap fitur atau milestone dianggap selesai jika dan hanya jika memenuhi seluruh kriteria berikut:
1. **Deterministic Tests Pass**: Lulus 100% tes unit dan integrasi (`cargo test`).
2. **Test Vectors Match**: Output hash blok genesis, tanda tangan dompet, dan transisi status cocok presisi dengan `tests/fixtures/test_vectors.json`.
3. **Clippy Clean**: `cargo clippy -- -D warnings` berjalan tanpa peringatan/kesalahan.
4. **Indonesian Language Compliance**: 100% variabel, tipe data, nama fungsi, dan komentar kode menggunakan Bahasa Indonesia.
5. **No Panic Vulnerabilities**: Tidak ada penggunaan `.unwrap()` atau `expect()` pada input pengguna atau deserialisasi data eksternal.
6. **Progress Tracker Updated**: `PROGRESS.md` diperbarui dengan status tugas dan hasil pengujian terkini.

---

## 5. System Prompt: Chain of Thought & Stop Conditions

### 5.1 Chain of Thought Mandat
Setiap kali agen AI melakukan penulisan atau refaktor kode:
1. **Analisis Konvensi**: Pastikan nama variabel dan fungsi dalam Bahasa Indonesia yang baku dan komunikatif.
2. **Pemeriksaan Skema**: Cocokkan urutan serialisasi dengan spesifikasi pada `SCHEMAS.md`.
3. **Verifikasi State Invariant**: Pastikan aturan `STATE_MACHINE.md` tidak dilanggar (misal: saldo tidak boleh negatif).
4. **Eksekusi Pengujian**: Jalankan `cargo test` untuk memverifikasi fungsionalitas.

### 5.2 Stop Conditions (Kondisi Berhenti Wajib)
Agen AI wajib berhenti dan meminta panduan pengguna jika:
- Ditemukan ambiguitas arsitektural yang berpotensi memecah konsensus (*fork*).
- Terjadi perubahan skema serialisasi yang merusak kompatibilitas data masa lalu.
- Pengguna meminta integrasi komponen eksternal baru yang belum tertera pada roadmap.

---

## 6. Pemisahan Peran Sub-Agent (Role Separation)

Untuk menjaga kualitas sistem, pengembangan dibagi menjadi 4 peran kerja virtual:
1. **Arsitek Inti (Core Systems Architect)**: Bertanggung jawab atas desain modularitas, struct data, dan eksekusi konsensus.
2. **Auditor Keamanan & Kriptografi (Security Auditor)**: Bertanggung jawab atas verifikasi tanda tangan digital, pencegahan *replay attack*, dan pembuatan *adversarial tests*.
3. **Insinyur Jaringan & API (Network & API Engineer)**: Bertanggung jawab atas integrasi `axum`, serialisasi JSON/RPC, dan sinkronisasi status.
4. **Spesialis Edukasi & Dokumentasi (Documentation Lead)**: Bertanggung jawab menyusun `DOKUMENTASI.md` (Bahasa Indonesia) dan `README.md` (Bahasa Inggris) dengan kejelasan penjelasan maksimal.

---

## 7. Git-Commit-per-Task & Rollback Discipline

- Format pesan komit wajib deskriptif:
  - `feat(kripto): implementasi hash kanonikal sha256 dan blok genesis`
  - `feat(konsensus): algoritma proof of work dan penyesuaian tingkat kesulitan`
  - `feat(transaksi): verifikasi tanda tangan ed25519 dan mempool`
  - `test(adversarial): uji ketahanan manipulasi hash dan double spending`
- Setiap komit harus meninggalkan basis kode dalam kondisi dapat dikompilasi (`cargo check` lulus).
