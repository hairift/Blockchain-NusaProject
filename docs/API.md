# Referensi API

Seluruh endpoint berada di bawah `/api/v1`. Basis URL bawaan:
`http://127.0.0.1:3000`.

Spesifikasi mesin: <http://127.0.0.1:3000/api/v1/openapi.json>

---

## 1. Bentuk Respons

### 1.1 Sukses

```json
{
  "sukses": true,
  "data": { },
  "meta": { }
}
```

`meta` hanya muncul pada endpoint yang mendukung paginasi.

### 1.2 Sukses dengan paginasi

```json
{
  "sukses": true,
  "data": [ ],
  "meta": {
    "halaman": 1,
    "per_halaman": 20,
    "total": 137,
    "total_halaman": 7
  }
}
```

### 1.3 Galat

```json
{
  "sukses": false,
  "galat": {
    "kode": "NONCE_TIDAK_BERURUTAN",
    "pesan": "nonce 5 tidak sesuai, diharapkan 4",
    "detail": null
  }
}
```

`kode` bersifat **stabil** dan aman dicocokkan oleh program. `pesan` berbahasa
Indonesia dan bisa berubah tanpa dianggap *breaking change*.

---

## 2. Kode Galat

| Kode | HTTP | Arti |
| --- | --- | --- |
| `ALAMAT_TIDAK_VALID` | 400 | Alamat bukan 64 karakter heksadesimal huruf kecil |
| `PERMINTAAN_TIDAK_VALID` | 400 | Body atau parameter tidak sesuai skema |
| `TRANSAKSI_TIDAK_SAH` | 400 | Bentuk transaksi melanggar aturan |
| `DATA_TIDAK_VALID` | 400 | Encoding biner tidak bisa dibaca |
| `FORMAT_KUNCI_TIDAK_VALID` | 400 | Kunci publik tidak bisa di-decode |
| `TIDAK_DITEMUKAN` | 404 | Blok, transaksi, atau akun tidak ada |
| `FAUCET_NONAKTIF` | 403 | Faucet dimatikan lewat konfigurasi |
| `SALDO_TIDAK_CUKUP` | 422 | Saldo pengirim kurang |
| `NONCE_TIDAK_SESUAI` | 422 | Nonce tidak cocok dengan state |
| `NONCE_TIDAK_BERURUTAN` | 422 | Nonce bukan penerus langsung |
| `TANDA_TANGAN_TIDAK_SAH` | 422 | Verifikasi Ed25519 gagal |
| `BIAYA_TERLALU_RENDAH` | 422 | Di bawah `BIAYA_MINIMUM` |
| `TRANSAKSI_SUDAH_ADA` | 409 | Hash sudah ada di mempool |
| `SEDANG_MENAMBANG` | 409 | Permintaan tambang bentrok |
| `PENAMBANGAN_DIBATALKAN` | 409 | Proses tambang dibatalkan |
| `KONSENSUS_DITOLAK` | 409 | Blok melanggar aturan konsensus |
| `MEMPOOL_PENUH` | 429 | Kapasitas penuh dan biaya terlalu rendah |
| `FAUCET_TERLALU_SERING` | 429 | Belum lewat jeda 60 detik |
| `GALAT_PENYIMPANAN` | 500 | Kegagalan basis data |

---

## 3. Endpoint Baca

Endpoint baca **tidak** dibatasi laju. Pembatasan hanya berlaku untuk endpoint
tulis.

### `GET /api/v1`

Indeks API: daftar endpoint yang tersedia beserta versi.

### `GET /api/v1/health`

```json
{
  "sukses": true,
  "data": {
    "status": "sehat",
    "versi": "0.2.1",
    "jaringan": "localnet",
    "tinggi": 42,
    "uptime_detik": 613,
    "sedang_menambang": false,
    "pelanggan_realtime": 1
  }
}
```

### `GET /api/v1/ringkasan`

Ringkasan untuk dasbor.

```json
{
  "sukses": true,
  "data": {
    "tinggi": 42,
    "jumlah_blok": 43,
    "jumlah_transaksi": 118,
    "jumlah_akun": 9,
    "total_suplai": 210000000000,
    "transaksi_tertunda": 0,
    "kesulitan": 3,
    "kesulitan_berikutnya": 3,
    "hash_pucuk": "0000a1b2…",
    "waktu_blok_rata_rata": 12.4,
    "hadiah_blok": 5000000000,
    "penambangan_otomatis": true,
    "id_jaringan": "localnet"
  }
}
```

`waktu_blok_rata_rata` bernilai `null` bila rantai belum punya cukup blok.
Blok genesis tidak pernah dipakai sebagai titik awal perhitungan karena waktunya
tetap dan tidak mencerminkan laju jaringan.

### `GET /api/v1/jaringan`

Statistik teknis node.

| Field | Arti |
| --- | --- |
| `tinggi` | Tinggi pucuk |
| `total_suplai` | Total NUSA yang beredar (unit terkecil) |
| `hadiah_blok` | Hadiah blok berikutnya |
| `waktu_blok_rata_rata` | Rata-rata detik per blok, `null` bila belum cukup |
| `kerja_kumulatif` | Jumlah `16^kesulitan` seluruh blok (string desimal) |
| `ukuran_penyimpanan` | Ukuran berkas basis data dalam byte |
| `jalur_penyimpanan` | Path basis data |
| `kesulitan` | Kesulitan saat ini |
| `perkiraan_hash_per_blok` | Perkiraan `16^kesulitan` |
| `waktu_blok_target` | Target detik per blok |
| `jumlah_akun` | Akun dengan saldo atau riwayat |
| `transaksi_tertunda` | Isi mempool |
| `penambangan_otomatis` | Status penambang |
| `alamat_penambang` | Alamat penerima hadiah, `null` bila tidak disetel |

### `GET /api/v1/aktivitas?jam=24`

Aktivitas per jam untuk grafik.

- `jam` — jumlah jam ke belakang, bawaan 24, maksimum 168.

```json
{
  "sukses": true,
  "data": [
    { "label": "14:00", "waktu": 1765000800, "transaksi": 3, "blok": 1 }
  ]
}
```

`label` dihitung dalam **UTC** oleh server. Antarmuka web mengabaikannya dan
memformat `waktu` ke zona waktu lokal peramban.

### `GET /api/v1/blok?halaman=1&per_halaman=20`

Daftar blok, terbaru lebih dulu.

- `halaman` — bawaan 1, minimum 1
- `per_halaman` — bawaan 20, maksimum 100

Setiap item berisi: `indeks`, `hash`, `hash_sebelumnya`, `waktu_dibuat`,
`jumlah_transaksi`, `ukuran_byte`, `tingkat_kesulitan`, `penambang`.

### `GET /api/v1/blok/:tinggi`

Detail satu blok, termasuk `daftar_transaksi` lengkap.

### `GET /api/v1/blok/:tinggi/bukti/:posisi`

Bukti inklusi Merkle untuk transaksi pada posisi tertentu (berbasis 0).

```json
{
  "sukses": true,
  "data": {
    "akar": "…",
    "posisi": 2,
    "langkah": [
      { "sisi": "kiri", "hash": "…" }
    ]
  }
}
```

### `GET /api/v1/transaksi?halaman=1&per_halaman=20`

Transaksi terkonfirmasi, terbaru lebih dulu. Setiap item berisi transaksi lengkap
ditambah `blok`, `posisi`, `waktu`, dan `urutan`.

### `GET /api/v1/transaksi/:hash`

Satu transaksi berdasarkan hash 64 heksadesimal.

### `GET /api/v1/akun/:alamat`

```json
{
  "sukses": true,
  "data": {
    "alamat": "…",
    "saldo": 15000000000,
    "nonce": 3,
    "jumlah_transaksi_masuk": 4,
    "jumlah_transaksi_keluar": 2,
    "riwayat": [
      {
        "hash": "…",
        "blok": 12,
        "posisi": 1,
        "waktu": 1765000800,
        "keluar": true,
        "jumlah": 500000000,
        "lawan": "…"
      }
    ]
  }
}
```

Alamat yang belum pernah muncul mengembalikan `saldo: 0` dan `riwayat: []`,
bukan 404. Ini memudahkan pengecekan saldo dompet baru.

### `GET /api/v1/mempool`

```json
{
  "sukses": true,
  "data": {
    "jumlah": 2,
    "kapasitas": 4096,
    "biaya_minimum": 10000,
    "total_biaya": 24000,
    "entri": [
      { "transaksi": { }, "waktu_masuk": 1765000800 }
    ]
  }
}
```

### `GET /api/v1/cari?q=...`

Pencarian seragam. Menerima:

- tinggi blok (`12`),
- hash blok atau transaksi (64 hex),
- alamat akun (64 hex).

```json
{
  "sukses": true,
  "data": { "tipe": "blok", "indeks": 12 }
}
```

`tipe` bernilai `blok`, `transaksi`, atau `akun`. Bila tidak ada yang cocok,
respons tetap `200` dengan `data: null`.

---

## 4. Endpoint Tulis

Endpoint di bawah ini dibatasi laju: **600 permintaan per menit per alamat IP**
(bawaan, dapat diubah lewat `batas_permintaan_per_menit`). Batas ukuran body
adalah **256 KiB**.

### `POST /api/v1/transaksi`

Mengirim transaksi yang sudah ditandatangani.

```json
{
  "jenis": "Transfer",
  "pengirim": "…64 hex…",
  "penerima": "…64 hex…",
  "jumlah": 500000000,
  "biaya_transaksi": 10000,
  "nonce": 4,
  "tanda_tangan": "…128 hex…",
  "hash": "…64 hex…"
}
```

Balasan: transaksi yang diterima, setelah hash dihitung ulang dan tanda tangan
diverifikasi. Status `200`.

Galat yang mungkin: `TRANSAKSI_TIDAK_SAH`, `TANDA_TANGAN_TIDAK_SAH`,
`NONCE_TIDAK_BERURUTAN`, `SALDO_TIDAK_CUKUP`, `BIAYA_TERLALU_RENDAH`,
`TRANSAKSI_SUDAH_ADA`, `MEMPOOL_PENUH`.

### `POST /api/v1/tambang`

Menambang satu blok dan menunggu sampai selesai.

```json
{ "alamat_penambang": "…64 hex…" }
```

Field boleh dikosongkan; node memakai alamat penambang bawaannya. Balasan: blok
baru. Status `200`.

Bila penambangan otomatis sedang berjalan, permintaan bisa ditolak dengan
`SEDANG_MENAMBANG`.

### `POST /api/v1/tambang/batal`

Meminta pembatalan proses tambang yang sedang berjalan. Balasan `200` dengan
`data: null` bila tidak ada proses aktif.

### `POST /api/v1/faucet`

Mengirim 100 NUSA ke alamat uji coba.

```json
{ "alamat": "…64 hex…" }
```

Balasan berisi `alamat`, `jumlah`, dan `transaksi` (hash). Jeda antar klaim untuk
alamat yang sama adalah **60 detik**; pelanggaran menghasilkan
`FAUCET_TERLALU_SERING` (429).

### `POST /api/v1/penambangan-otomatis`

```json
{ "aktif": true }
```

Mengaktifkan atau mematikan penambang latar belakang. Balasan berisi status
terbaru.

---

## 5. WebSocket

```
ws://127.0.0.1:3000/api/v1/ws
```

### 5.1 Peristiwa

```json
{ "jenis": "BlokBaru", "data": { } }
```

| `jenis` | Kapan dikirim |
| --- | --- |
| `BlokBaru` | Blok baru ditambahkan ke rantai |
| `TransaksiBaru` | Transaksi masuk mempool |
| `TransaksiTerkonfirmasi` | Transaksi masuk blok |
| `StatusPenambangan` | Penambang mulai/berhenti |
| `StatistikJaringan` | Ringkasan jaringan diperbarui |

### 5.2 Batas dan perilaku

| Aspek | Nilai |
| --- | --- |
| Koneksi bersamaan | 256 |
| Ping | Setiap 25 detik |
| Antrean pelanggan lambat | Frame dibuang, klien diberi pesan `"tertinggal"` |

Server memakai kanal `broadcast`. Klien yang tertinggal tidak memblokir klien
lain; ia menerima penanda bahwa ada peristiwa yang terlewat, lalu memuat ulang
data lewat HTTP.

### 5.3 Contoh klien

```js
const soket = new WebSocket('ws://127.0.0.1:3000/api/v1/ws');
soket.onmessage = (pesan) => {
  const peristiwa = JSON.parse(pesan.data);
  console.log(peristiwa.jenis, peristiwa.data);
};
```

---

## 6. Aset Statis

Node juga melayani hasil build web:

| Path | Isi |
| --- | --- |
| `/` | `index.html` |
| `/assets/*` | Berkas hasil Trunk |
| `/*` (fallback) | `index.html` untuk routing sisi klien |

Fallback SPA diperlukan agar `/blok/12` bisa dibuka langsung di peramban.

---

## 7. Batas Laju

Middleware token bucket per alamat IP.

- Kapasitas dan isi ulang: 600 permintaan per menit (bawaan).
- Hanya endpoint tulis yang dibatasi.
- Saat habis: status `429` dengan `Retry-After`.

---

## 8. Contoh dengan curl

```bash
# Ringkasan
curl -s http://127.0.0.1:3000/api/v1/ringkasan | jq

# Blok terbaru
curl -s "http://127.0.0.1:3000/api/v1/blok?per_halaman=3" | jq '.data[].indeks'

# Bukti Merkle transaksi pertama blok 1
curl -s http://127.0.0.1:3000/api/v1/blok/1/bukti/0 | jq

# Faucet
curl -s -X POST http://127.0.0.1:3000/api/v1/faucet \
  -H 'content-type: application/json' \
  -d '{"alamat":"'$ALAMAT'"}' | jq

# Tambang satu blok
curl -s -X POST http://127.0.0.1:3000/api/v1/tambang \
  -H 'content-type: application/json' -d '{}' | jq '.data.indeks'
```
