# Penyimpanan

NusaChain menyimpan seluruh state di **satu berkas basis data tertanam** (`redb`).
Dokumen ini menjelaskan skema, mengapa tabel indeks boleh hilang, dan cara
memulihkan data bila ada yang rusak.

---

## 1. Pilihan Teknologi

`redb` adalah basis data key-value murni Rust dengan transaksi ACID dan *MVCC*.
Alasan memilihnya dibanding PostgreSQL:

| Aspek | redb | PostgreSQL |
| --- | --- | --- |
| Instalasi | Tidak ada — bagian dari biner | Perlu server terpisah |
| Transaksi ACID | Ya, dalam satu proses | Ya, lewat jaringan |
| Cocok untuk *append-only* | Sangat cocok | Cocok |
| Multi-node | Tidak | Ya |
| Ukuran data nyaman | Sampai beberapa GB | Sangat besar |

Untuk proyek edukatif yang harus bisa dijalankan dengan `cargo run`, tidak ada
server basis data yang perlu dipasang adalah keuntungan besar. Konsekuensinya
dicatat jujur: **tidak bisa multi-node**.

---

## 2. Skema

Versi skema saat ini: `VERSI_SKEMA = 1`, disimpan di tabel `meta` dengan kunci
`versi_skema`.

| Tabel | Kunci | Nilai | Otoritatif |
| --- | --- | --- | --- |
| `blok` | `u64` (tinggi) | byte blok hasil encoding kanonikal | **Ya** |
| `transaksi` | `&str` (hash) | JSON `CatatanTransaksi` | Tidak |
| `transaksi_urut` | `u64` (urutan global) | `&str` (hash) | Tidak |
| `akun` | `&str` (alamat) | JSON `Akun` | Tidak |
| `alamat` | `&str` (`alamat:urutan`) | JSON `RujukanTransaksi` | Tidak |
| `meta` | `&str` | `&str` | Sebagian |
| `mempool` | `&str` (hash) | JSON `EntriMempool` | Tidak |

### 2.1 Mengapa hanya `blok` yang otoritatif

Tabel `blok` menyimpan byte blok lengkap hasil `encode_blok`. Dari tabel ini
saja, seluruh state lain bisa dibangun ulang:

```
blok → decode → daftar transaksi → terapkan berurutan → saldo & nonce setiap akun
```

Tabel lain adalah **indeks turunan** yang mempercepat pembacaan:

- `transaksi` dan `transaksi_urut` menghindari pemindaian seluruh blok saat
  membuka daftar transaksi terbaru.
- `akun` menyimpan saldo terakhir agar `GET /akun/:alamat` tidak perlu menghitung
  ulang dari genesis.
- `alamat` menyimpan riwayat per alamat dengan kunci gabungan sehingga paginasi
  riwayat murah.

Karena itu, bila indeks rusak atau tidak konsisten, jawabannya bukan "data
hilang", melainkan "bangun ulang indeks".

### 2.2 Kunci `meta`

| Kunci | Isi |
| --- | --- |
| `tinggi` | Tinggi pucuk rantai |
| `hash_pucuk` | Hash blok terakhir |
| `urutan_transaksi` | Penghitung urutan global untuk paginasi |
| `versi_skema` | Versi skema yang menulis berkas ini |

`hash_pucuk` dipakai untuk mendeteksi ketidakcocokan antara `meta` dan isi tabel
`blok` saat startup.

---

## 3. Alur Tulis

Satu blok baru ditulis dalam **satu transaksi redb**:

```
begin_write()
  ├─ masukkan blok ke tabel `blok`
  ├─ untuk setiap transaksi:
  │    ├─ tulis `CatatanTransaksi` ke `transaksi`
  │    ├─ tulis hash ke `transaksi_urut` (kunci = urutan++)
  │    └─ tulis `RujukanTransaksi` ke `alamat` untuk pengirim dan penerima
  ├─ tulis ulang `Akun` yang terdampak ke `akun`
  ├─ perbarui `tinggi`, `hash_pucuk`, `urutan_transaksi` di `meta`
commit()
```

Bila proses mati di tengah jalan, redb membatalkan seluruh transaksi. Tidak
mungkin ada blok tersimpan tanpa indeksnya, atau sebaliknya.

Mempool disimpan terpisah karena isinya berubah tanpa blok baru. Saat restart,
entri yang lebih tua dari `UMUR_MEMPOOL_DETIK` dibuang.

---

## 4. Startup

Urutan saat node menyala (`RuntimeNode::baru`):

1. Buka atau buat basis data di `jalur_data`.
2. Baca `versi_skema`. Bila lebih baru dari yang dikenal biner ini, hentikan
   dengan pesan jelas (downgrade tidak didukung).
3. Muat semua blok dari tabel `blok` lewat `muat_semua_blok`.
4. Bangun `RantaiBlok` lewat `dari_daftar_blok`, yang memvalidasi ulang seluruh
   rantai: hash, tautan antar blok, akar Merkle, bukti kerja, dan isi blok.
5. Bangun `StatusBukuBesar` dengan menerapkan setiap blok secara berurutan.
6. Muat mempool, buang entri kedaluwarsa.
7. Nyalakan penambang otomatis bila diaktifkan.

Langkah 4 dan 5 sengaja **tidak** memercayai indeks. Bila ada ketidakcocokan,
node tetap bisa jalan dengan state yang benar, dan pengguna disarankan menjalankan
`--bangun-ulang-indeks`.

### 4.1 Biaya startup

Validasi ulang seluruh rantai bersifat O(n) terhadap jumlah blok. Untuk rantai
dengan puluhan ribu blok ini masih di bawah satu detik. Bila nanti menjadi
masalah, solusinya adalah menyimpan *checkpoint* state terverifikasi, bukan
melewati validasi.

---

## 5. Membangun Ulang Indeks

```bash
cargo run --release -- --bangun-ulang-indeks
```

Perintah ini:

1. Mengosongkan `transaksi`, `transaksi_urut`, `akun`, dan `alamat`.
2. Membaca seluruh blok dari tabel `blok`.
3. Menulis ulang seluruh indeks dan `meta`.

Tabel `blok` tidak disentuh. Operasi ini aman dijalankan kapan saja dan
idempoten — menjalankannya dua kali menghasilkan indeks yang sama.

Gunakan bila:

- `GET /api/v1/akun/:alamat` memberi saldo yang tidak masuk akal,
- daftar transaksi terbaru kosong padahal blok berisi transaksi,
- proses sebelumnya mati tidak wajar saat menulis.

---

## 6. Reset

```bash
cargo run --release -- --reset
```

Menghapus berkas basis data sebelum start. Node akan menambang genesis baru.
**Seluruh riwayat hilang** — tidak ada konfirmasi interaktif, jadi hati-hati bila
dijalankan lewat skrip.

---

## 7. Lokasi Berkas

| Berkas | Bawaan | Isi |
| --- | --- | --- |
| Basis data | `data/nusachain.redb` | Seluruh state rantai |
| Kunci penambang dev | `data/penambang-dev.key` | Kunci privat penambang otomatis |

Keduanya **dikecualikan dari Git** melalui `.gitignore`. Kunci penambang dev
adalah kunci pengembangan; jangan pernah memakainya di jaringan dengan nilai
nyata.

Ubah lokasi lewat `NUSACHAIN_DATA`:

```bash
NUSACHAIN_DATA=/var/lib/nusachain/chain.redb cargo run --release
```

---

## 8. Backup

Karena semuanya di satu berkas, backup berarti menyalin berkas itu saat node
berhenti:

```bash
# Hentikan node lebih dulu (Ctrl+C) agar transaksi redb selesai
cp data/nusachain.redb data/cadangan-$(date +%Y%m%d).redb
```

Menyalin saat node berjalan bisa menghasilkan berkas yang tidak konsisten. Bila
perlu backup tanpa henti, gunakan snapshot tingkat sistem berkas.

---

## 9. Yang Belum Ada

| Fitur | Status |
| --- | --- |
| Migrasi skema otomatis | `VERSI_SKEMA` hanya diperiksa, belum ada migrator |
| Pruning blok lama | Belum — seluruh riwayat disimpan |
| Kompresi | Belum — byte blok disimpan apa adanya |
| Checkpoint state | Belum — startup selalu validasi ulang penuh |
| Basis data terpisah per node | Belum — bagian dari rencana multi-node |

Semuanya ada di [ROADMAP.md](ROADMAP.md).
