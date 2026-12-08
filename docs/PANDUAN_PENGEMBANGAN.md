# Panduan Pengembangan

Dokumen ini menjelaskan cara kerja di dalam repositori: gaya kode, alur kerja,
dan cara menambah fitur tanpa merusak konsensus.

---

## 1. Prasyarat

| Perkakas | Versi | Perintah pemasangan |
| --- | --- | --- |
| Rust | 1.82+ | `rustup update` |
| Target wasm | — | `rustup target add wasm32-unknown-unknown` |
| Trunk | 0.21+ | `cargo install trunk --locked` |
| rustfmt | — | `rustup component add rustfmt` |
| clippy | — | `rustup component add clippy` |

Opsional: `wasm-opt` (Binaryen) untuk mengecilkan `.wasm`. Trunk mengunduhnya
otomatis saat build pertama.

---

## 2. Perintah Harian

```bash
# Bangun seluruh workspace kecuali aplikasi web
cargo build

# Bangun aplikasi web (menghasilkan dist/)
cd apps/nusachain-web && trunk build

# Mode pengembangan dengan auto-reload
cd apps/nusachain-web && trunk serve

# Jalankan node
cargo run

# Seluruh pengujian
cargo test --workspace

# Pengujian satu crate
cargo test -p nusachain-core

# Lint (wajib bersih sebelum commit)
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check

# Format otomatis
cargo fmt --all
```

### 2.1 Mode pengembangan

Jalankan dua terminal:

```bash
# Terminal 1 — node
NUSACHAIN_AUTO_MINING=false cargo run

# Terminal 2 — antarmuka dengan hot reload
cd apps/nusachain-web && trunk serve
```

`trunk serve` mem-proxy `/api/` ke `http://127.0.0.1:3000`, sehingga antarmuka
di port 8080 tetap berbicara dengan node di port 3000. Mematikan penambang
otomatis membuat blok hanya bertambah saat Anda memintanya, yang jauh lebih
mudah diuji.

---

## 3. Gaya Kode

### 3.1 Bahasa

- **Penamaan, komentar, doc comment, pesan galat, dan dokumentasi memakai Bahasa
  Indonesia.**
- Nama dari pustaka eksternal dibiarkan apa adanya: `Serialize`, `Result`,
  `Option`, `Vec`, `HashMap`.
- Istilah teknis yang tidak punya padanan lazim tetap dipakai: *nonce*, *hash*,
  *mempool*, *Merkle root* (ditulis `akar_merkle` untuk nama field).

```rust
// Benar
pub struct AntreanTransaksi { /* … */ }
pub fn hitung_akar_merkle(daftar: &[String]) -> String { /* … */ }

// Salah
pub struct TxQueue { /* … */ }
pub fn compute_merkle_root(list: &[String]) -> String { /* … */ }
```

### 3.2 Penamaan

| Jenis | Gaya | Contoh |
| --- | --- | --- |
| Struct, enum, trait | `PascalCase` | `StatusBukuBesar` |
| Fungsi, variabel, field | `snake_case` | `hitung_ulang_hash` |
| Konstanta | `SCREAMING_SNAKE_CASE` | `BIAYA_MINIMUM` |
| Modul, berkas | `snake_case` | `detail_blok.rs` |

### 3.3 Tanpa angka ajaib

Setiap angka yang punya makna protokol harus menjadi konstanta bernama di
`nusachain-core::konstanta`:

```rust
// Salah
if transaksi.biaya_transaksi < 10_000 { /* … */ }

// Benar
if transaksi.biaya_transaksi < BIAYA_MINIMUM { /* … */ }
```

### 3.4 Tanpa kode mati

- Tidak ada `#[allow(dead_code)]` untuk menutupi fungsi yang tidak dipakai.
- Tidak ada `unwrap()` di jalur yang bisa gagal karena masukan pengguna. Gunakan
  `?` dan galat terstruktur.
- `expect()` hanya boleh dipakai untuk hal yang benar-benar tidak mungkin gagal,
  dengan pesan yang menjelaskan alasannya.

### 3.5 Aritmatika

Saldo, hadiah, dan biaya **wajib** memakai operasi yang diperiksa:

```rust
let total = jumlah
    .checked_add(biaya)
    .ok_or(GalatBlockchain::AritmatikaTidakValid {
        konteks: "total debit".to_string(),
    })?;
```

`saturating_*` dan `wrapping_*` dilarang di jalur nilai token: keduanya menyembunyikan
bug alih-alih melaporkannya.

---

## 4. Menambah Fitur

### 4.1 Menambah varian galat

1. Tambahkan varian di `crates/nusachain-core/src/galat.rs` dengan pesan Bahasa
   Indonesia yang menjelaskan nilai yang salah.
2. Petakan ke status HTTP dan kode stabil di `crates/nusachain-api/src/galat.rs`.
3. Tambahkan pengujian yang memicu varian tersebut.

Kode galat API **tidak boleh berubah** setelah dirilis — klien mencocokkannya.
Menambah varian baru aman; mengganti nama yang lama tidak.

### 4.2 Mengubah aturan konsensus

> Ini mengubah protokol. Rantai yang sudah ada bisa menjadi tidak valid.

1. Ubah konstanta atau logika di `nusachain-core`.
2. Naikkan `VERSI_ENCODING` bila tata letak byte berubah.
3. Perbarui pengujian yang ada, lalu tambahkan pengujian untuk aturan baru.
4. Perbarui [KONSENSUS.md](KONSENSUS.md).
5. Cantumkan di `CHANGELOG.md` sebagai *breaking change*.
6. Uji dengan `--reset` pada basis data baru **dan** pada basis data lama untuk
   memastikan perilakunya jelas.

### 4.3 Menambah endpoint API

1. Tambahkan DTO permintaan di `crates/nusachain-api/src/dto.rs` dengan
   `#[derive(Deserialize)]` dan nilai bawaan lewat `#[serde(default = "...")]`.
2. Tambahkan handler di `rute.rs`. Endpoint baca masuk `rute_baca`, endpoint tulis
   masuk `rute_tulis` agar otomatis dibatasi laju.
3. Daftarkan di `/api/v1` (indeks) **dan** di `openapi.json`.
4. Tambahkan fungsi pemanggil di `apps/nusachain-web/src/api.rs` bila antarmuka
   membutuhkannya.
5. Perbarui [API.md](API.md).

### 4.4 Menambah halaman antarmuka

1. Buat berkas di `apps/nusachain-web/src/halaman/`.
2. Daftarkan modulnya di `halaman/mod.rs`.
3. Tambahkan rute di `app.rs`.
4. Tambahkan entri navigasi di `komponen/tata_letak.rs` bila perlu.
5. Pastikan halaman bekerja di mode gelap **dan** terang, serta pada lebar 360px.

---

## 5. Menguji

### 5.1 Jenis pengujian yang ada

| Lokasi | Cakupan |
| --- | --- |
| `nusachain-core` | Aturan protokol: encoding, kripto, transaksi, blok, rantai, konsensus, status, mempool, dompet |
| `nusachain-storage` | Simpan/muat, bangun ulang indeks |
| `nusachain-node` | Faucet, runtime |
| `apps/nusachain-web/src/format.rs` | Format angka, nilai, hash, durasi |

### 5.2 Menulis pengujian konsensus

Gunakan pola yang sudah ada: tambang blok nyata, lalu rusak satu aspek dan
pastikan blok ditolak **pada pemeriksaan yang dimaksud**.

```rust
#[test]
fn blok_dengan_akar_merkle_palsu_ditolak() {
    // Tambang blok valid lebih dulu.
    let mut blok = tambang_lanjutan(&rantai, waktu);

    // Ganti badan blok tanpa menyentuh header: hanya pemeriksaan akar Merkle
    // yang bisa menangkapnya.
    blok.daftar_transaksi.pop();

    assert!(matches!(
        rantai.validasi_struktur_blok(&blok, waktu),
        Err(GalatBlockchain::AkarTransaksiTidakCocok { .. })
    ));
}
```

Kesalahan umum: mengubah field header **lalu** menghitung ulang hash. Blok akan
ditolak lebih awal karena bukti kerja, bukan karena aturan yang ingin diuji.

### 5.3 Menjalankan satu pengujian

```bash
cargo test -p nusachain-core blok_dengan_akar_merkle_palsu_ditolak -- --nocapture
```

---

## 6. Alur Kerja Git

### 6.1 Conventional Commits

```
feat: tambah endpoint bukti inklusi Merkle
fix: faucet tertahan karena pemeriksaan nonce penerbitan
docs: perbarui panduan penyimpanan
refactor: pisahkan encoder hash dari encoder penyimpanan
test: tambah pengujian retarget kesulitan
chore: naikkan versi leptos ke 0.8.23
```

Judul dalam Bahasa Indonesia, maksimal 72 karakter, tanpa titik di akhir.

### 6.2 Sebelum membuka pull request

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo build --release
cd apps/nusachain-web && trunk build --release
```

Kelima perintah harus berhasil. Jangan mengklaim pengujian lulus tanpa
menjalankannya.

---

## 7. Jebakan yang Sudah Diketahui

| Jebakan | Penjelasan |
| --- | --- |
| Hash dihitung dari JSON | Tidak deterministik. Selalu pakai `encoding`. |
| Tanda tangan masuk preimage hash | Ketergantungan melingkar; hash berubah setelah ditandatangani. |
| Menahan kunci tulis saat menambang | Memblokir seluruh API selama beberapa detik. Siapkan pekerjaan, lepas kunci, baru tambang. |
| Memakai `iter()` saat butuh `into_iter()` | Di Leptos, `view!` sering butuh nilai dimiliki. Pakai `.clone().into_iter()` bila perlu. |
| Lupa `data-target-path` pada `copy-dir` | Aset berakhir di `/public/...` padahal dirujuk dari `/...`. |
| Menambah kolom tabel tanpa header | Sel akan bergeser satu kolom; periksa jumlah `<th>` dan `<td>`. |
| Angka tetap di teks antarmuka | Selalu ambil dari API atau konstanta bersama, jangan tulis manual. |

---

## 8. Struktur Berkas Frontend

```
apps/nusachain-web/src/
├── main.rs           Titik masuk, memasang aplikasi ke #akar
├── app.rs            Router, tata letak, konteks tema dan toast
├── api.rs            Klien HTTP bertipe atas Amplop<T>
├── model.rs          Cermin tipe respons API
├── format.rs         Format angka, NUSA, hash, waktu, durasi
├── dom.rs            localStorage, clipboard, tema, waktu
├── realtime.rs       Langganan WebSocket dengan sambung ulang
├── komponen/         Ikon, elemen, tabel, toast, palet, tata letak
└── halaman/          Satu berkas per halaman
```

Aturan: halaman tidak memanggil `gloo_net` langsung. Semua akses jaringan lewat
`api.rs` agar tipe respons dan penanganan galat konsisten.
