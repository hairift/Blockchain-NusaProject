# Keamanan

Dokumen ini menjelaskan model ancaman NusaChain, apa yang sudah dimitigasi, dan
apa yang **belum** ditangani. Bagian terakhir sengaja tidak dikosongkan: proyek
yang mengaku aman di semua sisi lebih mencurigakan daripada proyek yang jujur
soal batasnya.

---

## 1. Ruang Lingkup

NusaChain adalah node tunggal untuk pembelajaran. Model ancamannya adalah:

- penyerang yang bisa mengirim permintaan HTTP ke node,
- penyerang yang bisa membuka situs web penjelajah,
- pengguna jahat yang mencoba memalsukan transaksi atau membanjiri mempool.

**Di luar ruang lingkup:** serangan jaringan peer-to-peer (belum ada jaringan),
serangan pada infrastruktur host, dan serangan kriptografis terhadap Ed25519 atau
SHA-256.

---

## 2. Mitigasi yang Sudah Ada

### 2.1 Integritas data

| Ancaman | Mitigasi |
| --- | --- |
| Blok diubah setelah ditambang | Hash header dihitung ulang saat verifikasi; perubahan apa pun membatalkan hash |
| Badan blok diubah tanpa mengubah header | `akar_transaksi` dibandingkan dengan akar Merkle hasil hitung ulang |
| Transaksi palsu disisipkan | Verifikasi tanda tangan Ed25519 terhadap `pengirim` |
| Hash transaksi dipalsukan klien | Node selalu menghitung ulang hash dari encoding kanonikal |
| Bukti inklusi palsu | Pemisahan domain Merkle (`0x00` daun, `0x01` simpul) mencegah serangan lapisan kedua |
| Rantai panjang tapi ringan | Pemilihan rantai memakai kerja kumulatif, bukan jumlah blok |

### 2.2 Pencegahan penggandaan

| Ancaman | Mitigasi |
| --- | --- |
| Transaksi yang sama dikirim dua kali | Nonce berurutan; nonce yang sudah terpakai ditolak |
| Dua transaksi dengan nonce sama | Keduanya tidak bisa masuk blok yang sama; state hanya menerima satu |
| Saldo dibelanjakan dua kali | `validasi_transfer` memeriksa saldo terhadap state sebelum menerapkan |

### 2.3 Integritas state

`StatusBukuBesar::terapkan_blok` bekerja pada **salinan** state, dan hanya
mengganti state asli bila seluruh transaksi berhasil diterapkan. Bila satu
transaksi gagal di tengah blok, state asli tidak tersentuh. Ini menghilangkan
kemungkinan state setengah terapkan.

Seluruh aritmatika saldo memakai `checked_add`/`checked_sub`. Kelebihan atau
kekurangan menghasilkan `AritmatikaTidakValid`, bukan nilai yang membungkus diam-diam.

### 2.4 Batas sumber daya

| Kendali | Nilai | Lokasi |
| --- | --- | --- |
| Ukuran body permintaan | 256 KiB | `rute::BATAS_BODY_BYTE` |
| Laju permintaan tulis | 600/menit/IP | `PembatasLaju` |
| Kapasitas mempool | 4.096 transaksi | `KAPASITAS_MEMPOOL` |
| Umur entri mempool | 3.600 detik | `UMUR_MEMPOOL_DETIK` |
| Transaksi per blok | 64 | `BATAS_TRANSAKSI_PER_BLOK` |
| Koneksi WebSocket | 256 | `ws::BATAS_KONEKSI` |
| Jeda faucet | 60 detik/alamat | `JEDA_FAUCET_DETIK` |
| Waktu blok di masa depan | 120 detik | `TOLERANSI_WAKTU_MASA_DEPAN_DETIK` |

Pembatasan laju memakai token bucket per alamat IP, hanya pada endpoint tulis.
Endpoint baca tidak dibatasi agar penjelajah tetap responsif.

### 2.5 Kunci privat

| Ancaman | Mitigasi |
| --- | --- |
| Kunci terkirim ke server | Tidak ada endpoint yang menerimanya; penandatanganan di peramban |
| Kunci bocor lewat log | `Debug` untuk `Dompet` mencetak `<disensor>` |
| Keacakan lemah | `OsRng` dengan backend `crypto.getRandomValues` |
| Kunci ter-commit ke Git | `data/` dan `*.key` ada di `.gitignore` |

### 2.6 Konfigurasi aman secara bawaan

- Node mengikat `127.0.0.1`, bukan `0.0.0.0`. Membuka ke jaringan harus keputusan
  sadar lewat `NUSACHAIN_BIND`.
- Tidak ada endpoint admin. Penambangan dan faucet dibatasi laju, bukan terbuka.
- Tidak ada kredensial di dalam kode maupun berkas konfigurasi.
- CORS dibatasi pada origin yang sama.

---

## 3. Yang Belum Ditangani

Daftar ini adalah utang keamanan yang diketahui. Jangan menganggap proyek ini
siap produksi.

### 3.1 Belum ada autentikasi

Tidak ada konsep pengguna, sesi, atau peran. Siapa pun yang bisa menjangkau API
bisa menambang, memakai faucet, dan mengirim transaksi. Untuk testnet lokal ini
sesuai rancangan; untuk jaringan publik, endpoint tulis perlu dikendalikan.

### 3.2 Kunci privat tanpa enkripsi

Kunci disimpan apa adanya di `localStorage`. Skrip apa pun yang berjalan di origin
yang sama bisa membacanya. Mitigasi yang direncanakan: enkripsi dengan passphrase
menggunakan PBKDF2/Argon2 sebelum disimpan.

### 3.3 Tidak ada checksum alamat

Salah satu karakter pada alamat tidak terdeteksi. Dana bisa terkirim ke alamat
yang tidak bisa dibuka siapa pun. Mitigasi yang direncanakan: encoding Bech32
dengan checksum.

### 3.4 Tidak ada perlindungan terhadap eclipse attack

Tidak relevan saat ini karena belum ada jaringan peer. Menjadi relevan begitu
sinkronisasi diimplementasikan.

### 3.5 Kesulitan maksimum membatasi biaya serangan

`KESULITAN_MAKSIMUM = 6` berarti biaya menambang satu blok sekitar 16 juta hash.
Dengan perangkat keras biasa itu hanya beberapa detik. Untuk jaringan dengan nilai
nyata, batas ini harus dinaikkan jauh. Batas rendah disengaja agar testnet lokal
tetap responsif.

### 3.6 Belum ada audit eksternal

Kode ini belum ditinjau pihak ketiga. Seluruh klaim keamanan di dokumen ini berasal
dari pengujian internal dan pembacaan kode, bukan audit independen.

### 3.7 Tidak ada pembatasan laju per akun

Pembatasan hanya per alamat IP. Penyerang dengan banyak IP bisa membanjiri mempool.
Mitigasi parsial: kebijakan biaya minimum dan pengusiran entri berbiaya rendah.

### 3.8 Tidak ada proteksi replay lintas jaringan

Transaksi tidak memuat *chain ID*. Transaksi yang ditandatangani untuk satu
jaringan bisa diputar ulang di jaringan lain yang memakai aturan sama. Belum
menjadi masalah karena hanya ada satu jaringan; harus diperbaiki sebelum ada
jaringan kedua.

---

## 4. Cara Melaporkan

Bila menemukan kerentanan:

1. Jangan membuka *issue* publik yang memuat detail eksploitasi.
2. Hubungi pemelihara proyek secara langsung.
3. Sertakan langkah reproduksi dan dampaknya.

**Jangan pernah** menyertakan kunci privat asli dalam laporan. Gunakan kunci yang
dibuat khusus untuk pengujian.

---

## 5. Daftar Periksa Sebelum Menjalankan di Jaringan

Bila suatu saat ingin menjalankan node yang bisa diakses publik:

- [ ] Ganti `NUSACHAIN_BIND` secara sadar dan pasang *reverse proxy* dengan TLS.
- [ ] Matikan faucet (`NUSACHAIN_FAUCET=false`).
- [ ] Naikkan `KESULITAN_MAKSIMUM` dan sesuaikan `KESULITAN_GENESIS`.
- [ ] Tambahkan autentikasi untuk endpoint tulis.
- [ ] Tambahkan *chain ID* ke preimage tanda tangan.
- [ ] Enkripsi kunci dompet di klien.
- [ ] Tambahkan checksum alamat.
- [ ] Siapkan backup basis data berkala.
- [ ] Lakukan audit kode oleh pihak ketiga.

---

## 6. Ringkasan

| Aspek | Status |
| --- | --- |
| Integritas blok dan transaksi | Terjaga oleh hash, Merkle, dan Ed25519 |
| Pencegahan penggandaan | Terjaga oleh nonce dan pemeriksaan saldo |
| Integritas state saat gagal | Terjaga oleh clone-then-commit |
| Batas sumber daya | Ada, dengan nilai konservatif |
| Kerahasiaan kunci privat | Terjaga dari server, tetapi tidak dari peramban |
| Kesiapan produksi | **Belum** |
