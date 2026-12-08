# Konsensus

NusaChain memakai **Proof-of-Work** dengan target kesulitan yang menyesuaikan
diri. Dokumen ini menjelaskan aturan yang berlaku, mengapa dipilih, dan apa yang
belum ada.

---

## 1. Parameter Protokol

| Parameter | Nilai | Konstanta |
| --- | --- | --- |
| Waktu blok target | 12 detik | `WAKTU_BLOK_TARGET_DETIK` |
| Jendela retarget | 6 blok | `JARAK_RETARGET` |
| Kesulitan genesis | 3 nol heksadesimal | `KESULITAN_GENESIS` |
| Kesulitan minimum | 2 | `KESULITAN_MINIMUM` |
| Kesulitan maksimum | 6 | `KESULITAN_MAKSIMUM` |
| Toleransi waktu masa depan | 120 detik | `TOLERANSI_WAKTU_MASA_DEPAN_DETIK` |
| Batas transaksi per blok | 64 | `BATAS_TRANSAKSI_PER_BLOK` |
| Hadiah blok awal | 50 NUSA | `HADIAH_BLOK_AWAL` |
| Interval halving | 210.000 blok | `INTERVAL_HALVING` |

Kesulitan dinyatakan sebagai **jumlah nol di depan hash**. Kesulitan 3 berarti
hash blok harus diawali `000`. Ruang hash efektif adalah `16^kesulitan`, jadi
kesulitan 3 berarti rata-rata 4.096 percobaan per blok.

---

## 2. Bukti Kerja

### 2.1 Apa yang di-hash

Hash blok dihitung **hanya dari header**, bukan dari seluruh badan blok:

```
hash = SHA-256(encode_header_blok(header))
```

Header memuat `akar_transaksi`, yaitu akar pohon Merkle atas seluruh transaksi.
Karena itu header sudah mengikat badan blok secara kriptografis, tanpa perlu
membaca seluruh transaksi saat memverifikasi.

Tata letak byte header (versi 1, little-endian):

```
magic            4 byte   "NUSB"
versi            1 byte   = 1
indeks           u64
waktu_dibuat     i64
hash_sebelumnya  u32 + utf8
akar_transaksi   u32 + utf8
tingkat_kesulitan u32
nonce            u64
```

### 2.2 Loop penambangan

```
nonce = 0
loop:
    header.nonce = nonce
    hash = SHA-256(header)
    if hash memenuhi target: selesai
    nonce += 1
    setiap 4096 iterasi: periksa sinyal pembatalan
```

Implementasi ada di `MesinKonsensus::tambang_blok`. Fungsi ini **murni**:
menerima header, target, dan `&AtomicBool`, lalu mengembalikan `Option<Blok>`.
`None` berarti dibatalkan.

### 2.3 Mengapa bisa dibatalkan

Penambangan berjalan di `tokio::task::spawn_blocking`, dan pembatalan diperiksa
setiap `INTERVAL_CEK_BATAL = 4096` iterasi. Tanpa pemeriksaan berkala, satu
permintaan tambang akan mengunci satu thread selama beberapa detik dan tidak
bisa dihentikan saat node dimatikan.

Node memeriksa sinyal ini saat menerima `Ctrl+C`, saat blok baru masuk dari
proses lain, dan saat pengguna menekan tombol batal di antarmuka.

---

## 3. Penyesuaian Kesulitan

Kesulitan ditinjau setiap **6 blok** (`JARAK_RETARGET`), dihitung dari
`hitung_kesulitan_berikutnya`:

```
waktu_aktual = waktu(blok terakhir) - waktu(blok ke-(n-6))
waktu_target = 6 × 12 detik = 72 detik

jika waktu_aktual < waktu_target / 2  → kesulitan + 1
jika waktu_aktual > waktu_target × 2  → kesulitan - 1
selain itu                            → kesulitan tetap
```

Hasilnya selalu dijepit ke rentang `[2, 6]`.

Konsekuensi penting: **perubahan kesulitan dibatasi satu langkah per jendela**.
Ini mencegah lonjakan drastis ketika laju hash tiba-tiba berubah, dengan
konsekuensi penyesuaian butuh beberapa jendela untuk mengejar perubahan besar.

### 3.1 Mengapa bukan rumus Bitcoin

Rumus Bitcoin mengalikan target dengan rasio waktu aktual/target secara langsung.
Itu benar untuk jaringan dengan hashrate besar dan stabil, tetapi terlalu sensitif
untuk jaringan kecil: satu blok yang kebetulan cepat bisa menurunkan target
secara berlebihan. Pendekatan satu langkah per jendela lebih stabil untuk
testnet lokal dan lebih mudah diuji.

---

## 4. Validasi Blok

`RantaiBlok::validasi_struktur_blok(&blok, sekarang)` menjalankan sepuluh
pemeriksaan berurutan. Urutannya disengaja: pemeriksaan murah lebih dulu.

1. **Indeks** harus `indeks_pucuk + 1`.
2. **Hash sebelumnya** harus sama dengan hash pucuk.
3. **Hash blok** harus cocok dengan hasil hitung ulang dari header.
4. **Waktu** tidak boleh lebih dari `sekarang + 120 detik`.
5. **Waktu** harus lebih besar dari waktu blok sebelumnya.
6. **Kesulitan** harus sama dengan hasil `hitung_kesulitan_berikutnya`.
7. **Bukti kerja**: hash harus memenuhi target kesulitan tersebut.
8. **Akar transaksi** harus sama dengan akar Merkle dari daftar transaksi.
9. **Jumlah transaksi** tidak boleh melebihi 64.
10. **Isi blok**: coinbase harus transaksi pertama, nilainya tidak melebihi
    `hadiah_pada_tinggi(tinggi) + total_biaya`, dan tidak boleh ada coinbase lain.

Pemeriksaan 8 adalah yang paling mudah terlewat: sebuah blok bisa memiliki
header valid dan bukti kerja valid, tetapi badannya sudah diubah. Hanya
perbandingan akar Merkle yang bisa menangkapnya.

### 4.1 Hadiah blok

```rust
hadiah_pada_tinggi(tinggi) = HADIAH_BLOK_AWAL >> era
era = tinggi / INTERVAL_HALVING
```

Bila `era >= 64`, hasilnya 0 (pergeseran 64 bit pada `u64` adalah perilaku tak
terdefinisi di Rust, jadi dijaga eksplisit).

Coinbase membayar `hadiah_pada_tinggi(tinggi) + total_biaya_blok`. Biaya
transaksi **tidak dibakar** — ia menjadi bagian dari pendapatan penambang.
Sebelumnya biaya hangus, yang berarti penambang tidak punya insentif memasukkan
transaksi.

---

## 5. Pemilihan Rantai

`RantaiBlok::kerja_kumulatif()` menjumlahkan `16^kesulitan` untuk setiap blok dan
mengembalikan `u128`. Rantai dengan kerja kumulatif lebih besar dianggap menang.

```
kerja_kumulatif = Σ 16^tingkat_kesulitan(blok_i)
```

Memakai `u128` karena akumulasi `16^6` per blok akan meluap pada `u64` setelah
sekitar 4 juta blok.

`adopsi_rantai_lebih_berat` menolak rantai dengan kerja lebih kecil atau sama
dengan rantai saat ini. Ini mencegah serangan "rantai panjang tapi ringan".

**Yang belum ada:** fungsi ini belum dipanggil dari jalur jaringan, karena
sinkronisasi peer belum diimplementasikan. Saat ini ia hanya dipakai di pengujian.

---

## 6. Yang Sengaja Tidak Ada

| Fitur | Alasan belum ada |
| --- | --- |
| Finalitas probabilistik | Butuh perhitungan kedalaman konfirmasi dan tampilan di UI. Belum dijadwalkan. |
| Fork choice dengan aturan tie-break | Kerja kumulatif sama belum ditangani khusus. |
| Reorganisasi otomatis | Tidak relevan sampai ada jaringan. |
| Konsensus alternatif (PoS) | Di luar cakupan proyek edukatif ini. |
| Penyesuaian kesulitan per-blok (DAG) | Model rantai linear dipilih agar mudah dipelajari. |

Rencana jangka panjang ada di [ROADMAP.md](ROADMAP.md).

---

## 7. Cara Menguji

```bash
# Seluruh pengujian konsensus dan rantai
cargo test -p nusachain-core konsensus
cargo test -p nusachain-core rantai

# Pengujian tertentu
cargo test -p nusachain-core blok_dengan_akar_merkle_palsu_ditolak
cargo test -p nusachain-core kesulitan_yang_diturunkan_ditolak
cargo test -p nusachain-core verifikasi_menolak_target_yang_tidak_terpenuhi
```

Pengujian konsensus mencakup: blok valid diterima, bukti kerja kurang ditolak,
kesulitan yang diturunkan ditolak, akar Merkle palsu ditolak, waktu di masa depan
ditolak, dan penambangan yang dibatalkan mengembalikan `None`.
