# Transaksi

Dokumen ini menjelaskan bentuk transaksi, cara hash-nya dihitung, aturan nonce,
dan kebijakan biaya. Semua tata letak byte di sini adalah **spesifikasi
protokol** — mengubahnya berarti mengubah versi encoding.

---

## 1. Struktur

```rust
pub struct Transaksi {
    pub jenis: JenisTransaksi,
    pub pengirim: String,        // 64 hex, kosong untuk penerbitan
    pub penerima: String,        // 64 hex
    pub jumlah: u64,             // satuan terkecil
    pub biaya_transaksi: u64,    // satuan terkecil
    pub nonce: u64,              // mulai dari 1
    pub tanda_tangan: Option<String>, // 128 hex
    pub hash: String,            // 64 hex
}
```

### 1.1 Satuan nilai

| Satuan | Nilai |
| --- | --- |
| 1 NUSA | `100_000_000` unit terkecil |

Seluruh nilai disimpan sebagai `u64` dalam unit terkecil. Tidak ada `f64` di
jalur mana pun yang menghitung saldo. Alasannya sederhana: `0.1 + 0.2 != 0.3`
pada bilangan pecahan biner, dan buku besar tidak boleh punya kesalahan
pembulatan.

Konversi tampilan dilakukan di lapisan UI (`format::nusa`), bukan di inti.

### 1.2 Jenis transaksi

| Jenis | Kode | Ditandatangani | Keterangan |
| --- | --- | --- | --- |
| `Transfer` | 1 | Ya | Perpindahan nilai antar akun |
| `HadiahPenambang` | 2 | Tidak | Coinbase, selalu transaksi pertama blok |
| `Faucet` | 3 | Tidak | Penerbitan testnet untuk pengembangan |
| `Genesis` | 4 | Tidak | Alokasi awal pada blok genesis |

`adalah_penerbitan()` mengembalikan `true` untuk ketiga jenis terakhir. Hanya
`Transfer` yang memerlukan tanda tangan dan memeriksa saldo pengirim.

---

## 2. Encoding Kanonikal

### 2.1 Mengapa biner, bukan JSON

Hash transaksi adalah komitmen kriptografis. Bila input hash berasal dari JSON:

- urutan kunci bisa berbeda antar implementasi,
- spasi dan *pretty print* bisa berubah,
- `serde_json` tidak menjamin representasi byte identik antar versi,
- angka besar bisa direpresentasikan sebagai string atau number.

Akibatnya dua node dengan transaksi yang "sama" bisa menghasilkan hash berbeda,
dan konsensus langsung rusak. Karena itu encoding ditulis manual.

### 2.2 Tata letak

Badan transaksi (inilah preimage hash):

```
magic            4 byte   "NUST"
versi            1 byte   = 1
jenis            1 byte   kode jenis
pengirim         u32 + utf8
penerima         u32 + utf8
jumlah           u64
biaya_transaksi  u64
nonce            u64
```

Encoding lengkap (untuk penyimpanan dan transportasi) menambahkan:

```
ada_tanda_tangan 1 byte   1 = ada, 0 = tidak
tanda_tangan     u32 + utf8   (hanya bila ada)
```

Semua bilangan bulat **little-endian**. Semua string diawali panjang `u32` dalam
satuan byte, lalu byte UTF-8-nya. Tidak ada padding dan tidak ada field implisit.

### 2.3 Tanda tangan tidak ikut di-hash

Ini detail yang mudah salah. Urutan yang benar:

1. Susun transaksi dengan `tanda_tangan = None`.
2. Hitung `hash = SHA-256(encode_transaksi_untuk_hash(tx))`.
3. Tandatangani `hash` dengan kunci privat Ed25519.
4. Isi `tanda_tangan`.

Bila tanda tangan dimasukkan ke preimage hash, muncul ketergantungan melingkar:
hash berubah setelah ditandatangani, sehingga tanda tangan tidak lagi valid
terhadap hash yang baru. Versi awal proyek ini memiliki bug tersebut; sekarang
dipisah menjadi dua fungsi:

- `encode_transaksi_untuk_hash` → preimage hash dan pesan yang ditandatangani
- `encode_transaksi` → bentuk lengkap untuk penyimpanan

### 2.4 Verifikasi

```rust
verifikasi_tanda_tangan_transaksi(&transaksi) -> Result<(), GalatBlockchain>
```

Langkahnya:

1. Hitung ulang hash dari badan transaksi; tolak bila berbeda dengan `hash`.
2. Decode `pengirim` menjadi `VerifyingKey` Ed25519.
3. Decode `tanda_tangan` menjadi `Signature`.
4. Verifikasi tanda tangan atas byte hash.

Node **tidak** memercayai `hash` yang dikirim klien. Ia selalu menghitung ulang.

---

## 3. Nonce

### 3.0 Nonce pada transaksi penerbitan

Transaksi penerbitan tidak punya pengirim, sehingga `nonce` dipakai sebagai
**pembeda unik**:

| Jenis | Isi `nonce` |
| --- | --- |
| `HadiahPenambang` | Tinggi blok |
| `Faucet` | Stempel waktu klaim (detik Unix) |

Tanpa pembeda ini, dua blok yang membayar hadiah dengan jumlah dan penerima sama
akan menghasilkan transaksi dengan **hash identik**. Akibatnya indeks transaksi
menyimpan satu catatan untuk banyak blok, dan penjelajah menampilkan transaksi
yang sama berulang kali.

`validasi_bentuk` menolak transaksi penerbitan dengan `nonce = 0`.

### 3.1 Nonce pada transfer

Nonce adalah nomor urut transaksi keluar milik satu akun, dimulai dari **1**.

```
nonce_diharapkan = akun.nonce_terakhir + 1
```

Transaksi ditolak bila `nonce != nonce_diharapkan` (`NonceTidakBerurutan`).
Aturan ini mencegah dua hal sekaligus:

- **Replay**: transaksi yang sama tidak bisa dimasukkan dua kali, karena nonce-nya
  sudah terpakai.
- **Penggandaan**: pengirim tidak bisa mengirim dua transaksi dengan nonce sama
  untuk membelanjakan saldo yang sama dua kali.

Konsekuensinya: transaksi harus masuk **berurutan**. Bila nonce 2 dikirim sebelum
nonce 1, ia akan ditolak sampai nonce 1 diterima. Dompet di peramban menghitung
nonce berikutnya dari `GET /api/v1/akun/:alamat` ditambah jumlah transaksi yang
sedang tertunda di sesi tersebut.

### 3.2 Pemilihan di mempool

`Mempool::pilih_untuk_blok` memilih transaksi dengan beberapa lintasan:

1. Urutkan kandidat berdasarkan biaya tertinggi.
2. Pilih transaksi yang nonce-nya sesuai untuk akun tersebut.
3. Bila satu lintasan tidak menambah apa pun, berhenti.

Pendekatan multi-lintasan diperlukan karena urutan biaya bisa menempatkan nonce 2
sebelum nonce 1. Lintasan pertama memilih nonce 1; lintasan berikutnya baru bisa
memilih nonce 2 karena nonce-nya sudah berurutan.

---

## 4. Biaya

| Aturan | Nilai |
| --- | --- |
| Biaya minimum masuk mempool | `10_000` unit (0,0001 NUSA) |
| Penerima biaya | Penambang, lewat coinbase |
| Biaya untuk transaksi penerbitan | Tidak diperiksa (0) |

Biaya **tidak dibakar**. Coinbase membayar
`hadiah_pada_tinggi(tinggi) + total_biaya_blok`, dan blok ditolak bila coinbase
melebihi jumlah itu. Dengan begitu total suplai hanya bertambah sebesar subsidi,
bukan subsidi ditambah biaya.

### 4.1 Kebijakan mempool

| Aturan | Nilai |
| --- | --- |
| Kapasitas | 4.096 transaksi |
| Umur maksimum | 3.600 detik (1 jam) |
| Pengusiran saat penuh | Biaya terendah dikeluarkan |

Saat mempool penuh, transaksi baru dengan biaya lebih tinggi akan mengusir
transaksi berbiaya terendah. Bila biaya transaksi baru lebih rendah dari semua
yang ada, ia ditolak dengan `MempoolPenuh`.

---

## 5. Pohon Merkle

### 5.1 Pemisahan domain

```
daun   = SHA-256(0x00 || encode_transaksi_untuk_hash(tx))
simpul = SHA-256(0x01 || anak_kiri || anak_kanan)
```

Prefiks `0x00` dan `0x01` mencegah **serangan lapisan kedua**: tanpa pemisahan,
sebuah simpul internal bisa dipalsukan sebagai daun, sehingga bukti inklusi untuk
transaksi yang tidak ada bisa dibuat.

### 5.2 Jumlah ganjil

Bila jumlah daun ganjil, daun terakhir diduplikasi. Ini konvensi yang umum dan
cukup untuk keperluan proyek ini.

### 5.3 Bukti inklusi

`bukti_merkle(daftar_hash, posisi)` mengembalikan `BuktiMerkle` berisi akar,
posisi, dan daftar `LangkahMerkle { sisi, hash }`. Verifikasi dilakukan dengan
`verifikasi_bukti_merkle`.

Bukti tersedia lewat API:

```
GET /api/v1/blok/:tinggi/bukti/:posisi
```

dan ditampilkan di halaman detail blok pada antarmuka.

---

## 6. Alur Lengkap Transfer

```
1. Peramban: baca nonce dari GET /api/v1/akun/:alamat
2. Peramban: susun Transaksi { jenis: Transfer, pengirim, penerima, jumlah,
                              biaya_transaksi, nonce, tanda_tangan: None }
3. Peramban: hash = SHA-256(encode_transaksi_untuk_hash(tx))
4. Peramban: tanda_tangan = Ed25519.sign(hash)
5. Peramban: POST /api/v1/transaksi
6. Node:     validasi_bentuk()
7. Node:     verifikasi_tanda_tangan_transaksi()
8. Node:     status.validasi_transfer(tx, nonce_diharapkan)
9. Node:     mempool.tambah(tx)  → cek biaya, nonce ganda, kapasitas
10. Node:    siarkan Peristiwa::TransaksiBaru
11. Penambang: pilih_untuk_blok → masukkan ke blok → tambang
12. Node:    status.terapkan_blok → saldo berubah, nonce naik
```

Kunci privat hanya hidup di langkah 4, di dalam peramban. Node tidak pernah
melihatnya.

---

## 7. Pengujian

```bash
cargo test -p nusachain-core transaksi
cargo test -p nusachain-core encoding
cargo test -p nusachain-core kripto
cargo test -p nusachain-core mempool
cargo test -p nusachain-core status
```

Cakupan: bentuk transaksi valid/tidak valid, deteksi tanda tangan palsu,
penolakan nonce berulang, penolakan saldo tidak cukup, urutan nonce di mempool,
pengusiran berdasarkan biaya, dan validitas bukti Merkle di semua posisi.
