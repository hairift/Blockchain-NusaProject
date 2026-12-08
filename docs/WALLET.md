# Dompet

Dompet NusaChain bersifat **non-kustodial**: kunci privat dibuat, disimpan, dan
dipakai untuk menandatangani **di dalam peramban**. Node tidak pernah menerima
kunci privat, dan tidak ada endpoint yang bisa memintanya.

Dokumen ini menjelaskan alurnya, batas keamanannya, dan mengapa beberapa hal
sengaja dibuat sederhana.

---

## 1. Prinsip

| Prinsip | Penerapan |
| --- | --- |
| Kunci tidak keluar dari perangkat | Penandatanganan memakai `nusachain-core` yang dikompilasi ke WASM |
| Tidak ada penyimpanan kunci di server | Node hanya menerima transaksi yang sudah ditandatangani |
| Keacakan kriptografis | `OsRng` dari `getrandom` dengan backend `crypto.getRandomValues` |
| Transaksi ditandatangani lokal | `Dompet::tanda_tangani` dijalankan di peramban |
| Peringatan jelas | Label **testnet** permanen di antarmuka |

---

## 2. Pembuatan Kunci

```rust
let dompet = Dompet::baru();          // OsRng
let alamat = dompet.alamat_hex();     // 64 hex, kunci publik Ed25519
```

- Kurva: **Ed25519** (`ed25519-dalek` 2.1).
- Kunci privat: 32 byte, ditampilkan sebagai 64 karakter heksadesimal.
- Alamat: kunci publik VerifyingKey (32 byte) dalam 64 karakter heksadesimal.

Alamat **adalah** kunci publik, bukan hash-nya. Konsekuensinya:

- Kelebihan: verifikasi tanda tangan tidak perlu mencari kunci publik di tempat
  lain — kuncinya ada di field `pengirim`.
- Kekurangan: alamat lebih panjang (64 karakter) dan tidak punya checksum.

Checksum sengaja belum ditambahkan agar format tetap sederhana dan mudah
diperiksa manual saat belajar. Untuk penggunaan nyata, checksum (mis. Bech32)
sebaiknya ditambahkan. Ini tercatat di [ROADMAP.md](ROADMAP.md).

---

## 3. Penyimpanan Lokal

Kunci privat disimpan di `localStorage` dengan kunci `nusachain-dompet`.

```
localStorage["nusachain-dompet"] = "<64 hex kunci privat>"
```

### 3.1 Apa artinya

- Kunci **tidak** dienkripsi. Siapa pun yang bisa menjalankan JavaScript di
  origin yang sama, atau yang punya akses ke profil peramban, bisa membacanya.
- Ini disengaja untuk kesederhanaan proyek edukatif, dan **bukan** praktik yang
  layak untuk dompet bernilai nyata.
- Antarmuka menampilkan peringatan ini secara eksplisit, bukan menyembunyikannya
  di balik dokumentasi.

### 3.2 Membuat cadangan

Halaman Dompet menyediakan tombol **Ekspor kunci** yang menampilkan 64 karakter
heksadesimal untuk dicatat di tempat aman. Tidak ada frasa pemulihan (seed
phrase) — kunci privat adalah satu-satunya rahasia.

Konsekuensi yang harus dipahami pengguna: **kehilangan kunci berarti kehilangan
akses selamanya**. Tidak ada mekanisme pemulihan, karena tidak ada pihak yang
memegang salinan.

### 3.3 Menghapus dompet

Tombol **Hapus dompet** membuang entri dari `localStorage` setelah konfirmasi.
Tindakan ini tidak bisa dibatalkan dan tidak memengaruhi saldo on-chain — saldo
tetap ada di rantai, tetapi tanpa kunci, dana tidak bisa dipindahkan.

---

## 4. Alur Mengirim Transaksi

```
1. Pengguna mengisi penerima, jumlah, dan biaya.
2. Peramban meminta GET /api/v1/akun/:alamat untuk mendapat nonce terakhir
   dan saldo.
3. Peramban menyusun Transaksi dengan nonce = nonce_terakhir + 1.
4. Peramban menghitung hash:
       hash = SHA-256(encode_transaksi_untuk_hash(tx))
5. Peramban menandatangani hash dengan kunci privat Ed25519.
6. Peramban mengisi field tanda_tangan lalu POST /api/v1/transaksi.
7. Node menghitung ulang hash, memverifikasi tanda tangan, memeriksa saldo
   dan nonce, lalu memasukkan ke mempool.
```

Langkah 4 dan 5 memakai **crate yang sama** dengan node (`nusachain-core`),
sehingga encoding byte-nya identik. Ini menghilangkan seluruh kelas bug
"tanda tangan valid di klien tapi ditolak node".

### 4.1 Nonce berurutan

Bila pengguna mengirim dua transaksi berturut-turut sebelum blok pertama
dikonfirmasi, transaksi kedua harus memakai nonce `nonce_terakhir + 2`. Antarmuka
menambahkan penghitung transaksi tertunda di sesi berjalan agar hal ini otomatis.
Bila pengguna menutup tab, penghitung itu hilang dan transaksi berikutnya bisa
ditolak dengan `NONCE_TIDAK_BERURUTAN` sampai rantai mengejar.

Ini keterbatasan yang diketahui, bukan bug tersembunyi.

---

## 5. Faucet

Untuk mencoba tanpa menambang, tersedia faucet testnet:

```
POST /api/v1/faucet  { "alamat": "…" }
```

- Jumlah: **100 NUSA** per klaim.
- Jeda: **60 detik** per alamat.
- Faucet bisa dimatikan lewat `NUSACHAIN_FAUCET=false`.

Faucet menerbitkan koin baru, sehingga menambah total suplai. Ini disengaja untuk
lingkungan pengembangan dan **tidak boleh** ada di jaringan dengan nilai nyata.

---

## 6. Batas Keamanan

Yang **sudah** ditangani:

| Ancaman | Mitigasi |
| --- | --- |
| Kunci dikirim ke server | Tidak ada endpoint yang menerima kunci privat |
| Kunci tercetak di log | `Debug` untuk `Dompet` mencetak `<disensor>` |
| Keacakan lemah | `OsRng` → `crypto.getRandomValues` |
| Replay transaksi | Nonce berurutan yang diperiksa state |
| Tanda tangan dipalsukan | Verifikasi Ed25519 di node |
| Hash dimanipulasi | Node selalu menghitung ulang hash |

Yang **belum** ditangani:

| Ancaman | Dampak | Rencana |
| --- | --- | --- |
| XSS di origin yang sama | Kunci bisa dibaca skrip berbahaya | Enkripsi dengan passphrase (ROADMAP) |
| Akses fisik ke profil peramban | Kunci bisa dibaca | Di luar cakupan proyek |
| Tidak ada checksum alamat | Salah ketik tidak terdeteksi | Bech32 (ROADMAP) |
| Tidak ada verifikasi klien | Pengguna memercayai node | Light client (ROADMAP) |
| `localStorage` tanpa enkripsi | Kunci tersimpan apa adanya | Sama dengan XSS di atas |

---

## 7. Pengujian

Pengujian dompet ada di `crates/nusachain-core/src/dompet.rs` dan mencakup:

- pasangan kunci dibuat dengan panjang yang benar,
- alamat deterministik dari kunci privat yang sama,
- tanda tangan valid diterima,
- tanda tangan atas data lain ditolak,
- alamat yang bukan hex ditolak,
- `Debug` tidak membocorkan kunci.

```bash
cargo test -p nusachain-core dompet
```

Pengujian end-to-end lewat antarmuka dilakukan manual: buat dompet, klaim faucet,
kirim transfer, lalu periksa bahwa saldo berubah dan transaksi muncul di blok.

---

## 8. Peringatan

> **Dompet ini untuk latihan.**
> Token NUSA tidak memiliki nilai ekonomi. Kunci privat disimpan tanpa enkripsi
> di penyimpanan peramban. Jangan pernah memakai kunci ini untuk menyimpan nilai
> nyata, dan jangan memakai ulang kunci ini di jaringan lain.
