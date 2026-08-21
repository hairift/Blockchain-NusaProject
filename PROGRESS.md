# PROGRESS.md: Pelacak Kemajuan Proyek (NusaChain)

Dokumen ini mencatat status terkini setiap tonggak pencapaian (*Milestone*), daftar tugas, serta riwayat pengujian pada repositori **NusaChain**.

---

## 1. Ringkasan Status Tonggak Pencapaian (Milestones)

| Milestone | Deskripsi | Status | Persentase |
| :--- | :--- | :---: | :---: |
| **Milestone 1** | Tata Kelola, Dokumen Spesifikasi, AI Rules & Vektor Uji | 🟢 **SELESAI** | 100% |
| **Milestone 2** | Modul Kripto, Struktur Blok, Genesis Block & Rantai Data | 🟢 **SELESAI** | 100% |
| **Milestone 3** | Mesin Konsensus Proof-of-Work & Dynamic Difficulty | 🟢 **SELESAI** | 100% |
| **Milestone 4** | Struktur Transaksi, Mempool, & State Machine Ledger | 🟢 **SELESAI** | 100% |
| **Milestone 5** | Dompet Digital Ed25519 & Verifikasi Tanda Tangan | 🟢 **SELESAI** | 100% |
| **Milestone 6** | REST API Node Server (Axum) & Web Explorer UI | 🟢 **SELESAI** | 100% |
| **Milestone 7** | Uji Adversarial, Multi-Node Harness, & Verifikasi Konsensus | 🟢 **SELESAI** | 100% |

---

## 2. Checklist Rinci per Tugas

### Milestone 1: Tata Kelola & Spesifikasi
- [x] Inisialisasi proyek Cargo Rust (`Cargo.toml`).
- [x] Pembuatan dokumen tata kelola `AGENT_SPEC.md`.
- [x] Pembuatan Architectural Decision Record `ARCHITECTURE.md`.
- [x] Pembuatan spesifikasi serialisasi deterministik `SCHEMAS.md`.
- [x] Pembuatan aturan transisi status buku besar `STATE_MACHINE.md`.
- [x] Konfigurasi berkas aturan AI (`.cursorrules`, `CLAUDE.md`, `.windsurfrules`).
- [x] Pembuatan dokumen edukatif `DOKUMENTASI.md` (Bahasa Indonesia).
- [x] Pembuatan dokumentasi teknis `README.md` (Bahasa Inggris).
- [x] Pembuatan berkas vektor uji `tests/fixtures/test_vectors.json`.
- [x] Pembuatan skrip otomasi `scripts/verifikasi_konsensus.ps1` dan `scripts/simulasi_jaringan.ps1`.

### Milestone 2: Core Blockchain
- [x] Implementasi modul `src/kripto/mod.rs` (Fungsi SHA-256 kanonikal).
- [x] Implementasi `src/blok.rs` (Struktur `Blok`, `HeaderBlok`, perhitungan hash, Genesis Block).
- [x] Implementasi `src/rantai.rs` (Struktur `RantaiBlok`, validasi integritas rantai).
- [x] Unit testing modul blok dan rantai.

### Milestone 3: Konsensus Proof of Work
- [x] Implementasi `src/konsensus.rs` (Algoritma mining PoW dan validasi target kesulitan).
- [x] Unit testing PoW deterministik.

### Milestone 4: Transaksi & Status
- [x] Implementasi `src/transaksi.rs` (Transaksi reguler dan Coinbase).
- [x] Implementasi `src/status.rs` (Mutasi saldo akun, validasi nonce dan biaya).
- [x] Implementasi antrean transaksi (*Mempool*).

### Milestone 5: Dompet Kripto Ed25519
- [x] Implementasi `src/dompet.rs` (Keypair generator, address generation, sign & verify).
- [x] Unit testing verifikasi tanda tangan transaksi.

### Milestone 6: REST API Node & Web Explorer
- [x] Implementasi `src/api.rs` (Endpoint HTTP REST via Axum).
- [x] Web UI Dashboard & Block Explorer (`static/index.html`, `static/app.js`, `static/style.css`).

### Milestone 7: Pengujian Menyeluruh
- [x] Pengujian vektor uji deterministik (`tests/uji_vektor_deterministik.rs`).
- [x] Pengujian ketahanan serangan (*Adversarial test suite*: `tests/uji_serangan_kriptografis.rs`).
- [x] Verifikasi konsensus mandiri multi-node.

---

## 3. Log Pengujian Terakhir
* **Hasil Uji Unit & Integrasi**: 21 lulus dari 21 tes (100% Passed).
* **Status Clippy**: 0 Peringatan / 0 Kesalahan (`cargo clippy -- -D warnings` Lolos Bersih).
