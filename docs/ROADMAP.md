# Peta Jalan

Dokumen ini menyatakan apa yang direncanakan, apa yang **tidak** direncanakan,
dan mengapa. Urutan prioritas ditentukan oleh mana yang paling menutup jarak
antara "demo yang meyakinkan" dan "jaringan yang benar-benar berjalan".

---

## Status Saat Ini — v0.2.1

| Area | Status |
| --- | --- |
| Encoding kanonikal berversi | Selesai |
| Pohon Merkle dengan bukti inklusi | Selesai |
| Tanda tangan Ed25519 | Selesai |
| Proof-of-Work dengan pembatalan | Selesai |
| Retarget kesulitan 6 blok | Selesai |
| Buku besar berbasis akun dengan nonce | Selesai |
| Mempool dengan kebijakan biaya | Selesai |
| Penyimpanan persisten + bangun ulang indeks | Selesai |
| API HTTP + WebSocket + pembatas laju | Selesai |
| Penjelajah Leptos (gelap/terang, responsif) | Selesai |
| Dompet non-kustodial di peramban | Selesai |
| **Jaringan peer-to-peer** | **Belum** |
| **Sinkronisasi blok antar node** | **Belum** |

---

## v0.3.0 — Jaringan

Prioritas tertinggi, karena tanpa ini kata "blockchain" hanya berlaku untuk satu
proses.

| Fitur | Catatan |
| --- | --- |
| Protokol handshake peer | Versi protokol, tinggi pucuk, kerja kumulatif |
| Sinkronisasi blok awal (*initial block download*) | Unduh header dulu, lalu badan blok secara paralel |
| Penyebaran blok dan transaksi | *Gossip* dengan deduplikasi berbasis hash |
| Manajemen peer | Batas koneksi, skor peer, larangan sementara |
| Reorganisasi rantai | Aktifkan `adopsi_rantai_lebih_berat` di jalur jaringan |
| Basis data terpisah per node | redb tetap bisa dipakai; satu berkas per node |

**Keputusan terbuka:** memakai `libp2p` (banyak fitur, dependensi besar) atau
protokol TCP sederhana buatan sendiri (kecil, mudah dipelajari, tanpa NAT
traversal). Untuk tujuan edukatif, protokol sederhana lebih masuk akal; untuk
kebutuhan nyata, `libp2p` lebih tepat. Keputusan diambil saat implementasi dimulai.

**Konsekuensi yang harus diterima:** selama satu node, seluruh klaim
"desentralisasi" tidak berlaku. Dokumentasi sudah menyatakannya.

---

## v0.4.0 — Keamanan Dompet dan Alamat

| Fitur | Alasan |
| --- | --- |
| Enkripsi kunci dengan passphrase | `localStorage` saat ini menyimpan kunci apa adanya |
| Argon2id untuk derivasi kunci | Lebih tahan terhadap serangan kamus daripada PBKDF2 |
| Encoding alamat Bech32 dengan checksum | Salah ketik saat ini tidak terdeteksi |
| *Chain ID* di preimage tanda tangan | Mencegah replay lintas jaringan |
| Frasa pemulihan (BIP-39) | Opsional; memudahkan pencatatan tanpa menyalin hex |

Urutan penting: *chain ID* harus masuk **sebelum** ada jaringan kedua, karena
menambahkannya setelah itu membatalkan semua tanda tangan lama.

---

## v0.5.0 — Operasi dan Observabilitas

| Fitur | Alasan |
| --- | --- |
| Metrik Prometheus | Tinggi rantai, ukuran mempool, laju blok, latensi API |
| Endpoint kesiapan terpisah dari kesehatan | Untuk orkestrator kontainer |
| Pruning blok lama | Basis data tumbuh tanpa batas saat ini |
| Migrasi skema otomatis | `VERSI_SKEMA` baru diperiksa, belum ada migrator |
| Checkpoint state | Mempercepat startup pada rantai panjang |
| Autentikasi endpoint tulis | Saat ini terbuka bagi siapa pun yang bisa menjangkau API |

---

## v0.6.0 — Pengalaman Pengguna

| Fitur | Alasan |
| --- | --- |
| Pencarian dengan riwayat dan saran | Palet perintah masih sederhana |
| Notifikasi transaksi masuk | Saat ini hanya toast saat halaman dibuka |
| Ekspor riwayat akun ke CSV | Berguna untuk analisis |
| Grafik laju hash dan ukuran blok | Statistik node masih berupa angka |
| Pemilih jaringan | Belum relevan sebelum ada jaringan kedua |
| Halaman blok dengan navigasi sebelumnya/berikutnya | Saat ini harus lewat daftar |

---

## v1.0.0 — Kriteria Kelayakan

Rilis 1.0.0 hanya ditandai bila seluruh syarat berikut terpenuhi:

- [ ] Minimal tiga node tersinkronisasi secara otomatis
- [ ] Reorganisasi rantai teruji dengan skenario fork nyata
- [ ] Audit keamanan oleh pihak ketiga
- [ ] Uji beban: 1.000 transaksi per detik pada mempool
- [ ] Uji ketahanan: node pulih dari mati mendadak tanpa kehilangan data
- [ ] Cakupan pengujian ≥ 80% pada `nusachain-core`
- [ ] Dokumentasi operasi lengkap dan teruji di Linux serta Windows

---

## Tidak Direncanakan

Dinyatakan jelas agar tidak ada harapan yang salah:

| Fitur | Alasan |
| --- | --- |
| Kontrak pintar / VM | Mengubah proyek menjadi platform yang jauh lebih besar; di luar cakupan edukatif |
| Token ERC-20 atau aset ganda | Fokus pada satu token agar aturan tetap bisa dipahami |
| Konsensus Proof-of-Stake | Menarik, tetapi menambah kompleksitas yang menutupi dasar PoW |
| Privasi (ring signature, zk) | Butuh riset mendalam dan audit khusus |
| Kesesuaian dengan Ethereum | Tidak ada tujuan interoperabilitas |
| Dompet perangkat keras | Di luar cakupan perangkat lunak |
| Nilai ekonomi | Token NUSA tidak pernah dimaksudkan memiliki nilai |

---

## Cara Mengusulkan Perubahan

1. Buka *issue* dengan label `usulan` yang menjelaskan masalah, bukan hanya solusi.
2. Jelaskan dampaknya terhadap konsensus (bila ada).
3. Bila menyentuh protokol, sertakan rencana migrasi.
4. Tunggu tanggapan sebelum mengerjakan implementasi besar.

---

## Riwayat Versi

| Versi | Perubahan pokok |
| --- | --- |
| 0.1.0 | Versi awal: satu crate, hash dari `format!`, tanpa penyimpanan |
| **0.2.0** | Workspace lima crate, encoding kanonikal, Merkle nyata, penyimpanan redb, retarget kesulitan, antarmuka Leptos, dompet di peramban |

Rincian lengkap ada di [CHANGELOG](../CHANGELOG.md).
