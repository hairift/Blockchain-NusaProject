# SCHEMAS.md: Spesifikasi Serialisasi Data Deterministik & Hashing (NusaChain)

Dokumen ini mendefinisikan skema data kanonikal dan aturan deterministik untuk kalkulasi hash dalam **NusaChain**. Aturan ini menjamin bahwa seluruh node menghasilkan hash yang identik untuk data yang sama.

---

## 1. Skema Header Blok & Aturan Hashing

### 1.1 Struktur Header Blok (`HeaderBlok`)
Header blok adalah intisari metadata yang menjadi input fungsi hash konsensus.

| Urutan | Nama Bidang (*Field*) | Tipe Data | Deskripsi |
| :---: | :--- | :--- | :--- |
| 1 | `indeks` | `u64` (Little Endian / Desimal) | Nomor blok (0 = Genesis) |
| 2 | `waktu_dibuat` | `i64` (Unix Timestamp Detik) | Waktu blok dibuat |
| 3 | `hash_sebelumnya` | `String` (64 karakter heksadesimal) | Hash dari blok sebelumnya |
| 4 | `akar_transaksi` | `String` (64 karakter heksadesimal) | Hash gabungan seluruh transaksi |
| 5 | `tingkat_kesulitan` | `u32` (Desimal) | Jumlah nol di awal hash yang diwajibkan |
| 6 | `nonce` | `u64` (Desimal) | Angka acak penambangan (*Proof of Work*) |

### 1.2 Format String Kanonikal Hash Blok
String kanonikal sebelum di-hash dengan SHA-256 dirangkai dengan pemisah titik dua (`:`):

$$\text{StringKanonikal} = \text{indeks} : \text{waktu\_dibuat} : \text{hash\_sebelumnya} : \text{akar\_transaksi} : \text{tingkat\_kesulitan} : \text{nonce}$$

**Contoh:**
`0:1700000000:0000000000000000000000000000000000000000000000000000000000000000:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855:2:1042`

$$\text{HashBlok} = \text{SHA-256}(\text{StringKanonikal})$$

---

## 2. Skema Transaksi & Hashing

### 2.1 Struktur Transaksi (`Transaksi`)

| Urutan | Nama Bidang (*Field*) | Tipe Data | Deskripsi |
| :---: | :--- | :--- | :--- |
| 1 | `pengirim` | `String` (Alamat Hex / "COINBASE") | Alamat pengirim koin |
| 2 | `penerima` | `String` (Alamat Hex) | Alamat penerima koin |
| 3 | `jumlah` | `u64` (Satuan koin dasar / Nusa) | Nominal yang dikirim |
| 4 | `biaya_transaksi` | `u64` (Satuan koin dasar / Nusa) | Biaya gas/fee untuk penambang |
| 5 | `nonce` | `u64` | Nomor urut transaksi pengirim |
| 6 | `tanda_tangan` | `Option<String>` (128 char hex) | Tanda tangan digital Ed25519 |
| 7 | `hash` | `String` (64 karakter heksadesimal) | Hash identitas transaksi |

### 2.2 Format String Kanonikal Transaksi
Untuk menandatangani dan menghitung hash identitas transaksi:

$$\text{DataTransaksi} = \text{pengirim} : \text{penerima} : \text{jumlah} : \text{biaya\_transaksi} : \text{nonce}$$

$$\text{HashTransaksi} = \text{SHA-256}(\text{DataTransaksi})$$

Tanda tangan digital Ed25519 dibubuhkan terhadap `HashTransaksi` menggunakan *Private Key* pengirim (kecuali transaksi Coinbase yang tidak memerlukan tanda tangan).

---

## 3. Skema Blok Lengkap (`Blok`)

Struktur blok membungkus header dan daftar transaksi:

```json
{
  "indeks": 1,
  "waktu_dibuat": 1700000100,
  "hash_sebelumnya": "00a1b2c3...",
  "akar_transaksi": "4f5e6d...",
  "tingkat_kesulitan": 2,
  "nonce": 5231,
  "hash": "00789abc...",
  "daftar_transaksi": [
    {
      "pengirim": "COINBASE",
      "penerima": "a1b2c3d4e5f6...",
      "jumlah": 50,
      "biaya_transaksi": 0,
      "nonce": 0,
      "tanda_tangan": null,
      "hash": "..."
    }
  ]
}
```

---

## 4. Skema Status Akun (`Akun`)

Dalam state ledger (`StatusBukuBesar`):

```json
{
  "alamat": "3b4f6a...",
  "saldo": 1500,
  "nonce_terakhir": 3
}
```
- `saldo`: Saldo koin Nusa yang dimiliki alamat.
- `nonce_terakhir`: Jumlah transaksi keluar yang telah berhasil dieksekusi oleh akun ini.
