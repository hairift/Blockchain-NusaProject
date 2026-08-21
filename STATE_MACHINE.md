# STATE_MACHINE.md: Mesin Status & Aturan Transisi Buku Besar (NusaChain)

Dokumen ini mendefinisikan aturan formal transisi status (*State Transition Rules*) untuk buku besar **NusaChain**.

---

## 1. Definisi Status Buku Besar (*Ledger State*)

Status dunia (*World State*) pada blok ke-$n$, disimbolkan sebagai $S_n$, didefinisikan sebagai pemetaan alamat ke objek akun:

$$S_n = \{ \text{Alamat}_i \mapsto (\text{saldo}_i, \text{nonce}_i) \}$$

- **Status Awal ($S_0$)**: Status setelah diterapkannya Blok Genesis. Pada kondisi default, Genesis dapat memiliki alokasi awal (*Premine/Genesis allocation*) atau saldo kosong.

---

## 2. Fungsi Transisi Status (*State Transition Function*)

Fungsi transisi status diekspresikan sebagai:

$$S_{n+1} = \text{TerapkanBlok}(S_n, B_{n+1})$$

Di mana $B_{n+1}$ adalah blok baru yang valid.

```mermaid
graph LR
    S0["Status Saat Ini (S_n)"] --> Apply["TerapkanBlok(S_n, B)"]
    B["Blok Baru (B_n+1)"] --> Apply
    Apply --> ValBlock{"Validasi Blok & PoW?"}
    ValBlock -- Tidak --> RejectBlock["Tolak Blok (Panic / Rollback)"]
    ValBlock -- Ya --> LoopTx["Loop Transaksi"]
    LoopTx --> ValTx{"Validasi Transaksi?"}
    ValTx -- Tidak --> RejectTx["Gugurkan Blok"]
    ValTx -- Ya --> Mutate["Mutasi Saldo & Nonce"]
    Mutate --> S1["Status Baru (S_n+1)"]
```

---

## 3. Aturan Transisi per Transaksi ($T$)

Untuk setiap transaksi $T = (\text{pengirim}, \text{penerima}, \text{jumlah}, \text{biaya}, \text{nonce}, \text{tanda\_tangan})$ dalam blok:

### 3.1 Kasus Transaksi Coinbase ($T.\text{pengirim} = \text{"COINBASE"}$)
1. **Jumlah**: $T.\text{jumlah} = \text{HADIAH\_BLOK} + \sum \text{biaya\_transaksi\_lain}$.
2. **Biaya**: $T.\text{biaya} = 0$.
3. **Eksekusi**:
   $$S_{n+1}[T.\text{penerima}].\text{saldo} \leftarrow S_n[T.\text{penerima}].\text{saldo} + T.\text{jumlah}$$

### 3.2 Kasus Transaksi Standar Pengguna ($T.\text{pengirim} \neq \text{"COINBASE"}$)
Validasi wajib lolos seluruh kondisi berikut secara sekuensial:
1. **Verifikasi Kunci & Tanda Tangan**:
   - `T.pengirim` harus berupa kunci publik Ed25519 yang valid.
   - `T.tanda_tangan` harus sah memverifikasi `T.hash` menggunakan `T.pengirim`.
2. **Verifikasi Nonce**:
   - `T.nonce` harus tepat bernilai $S_n[T.\text{pengirim}].\text{nonce} + 1$.
3. **Verifikasi Saldo Cukup**:
   - Total pengeluaran: $\text{Total} = T.\text{jumlah} + T.\text{biaya}$.
   - Harus memenuhi: $S_n[T.\text{pengirim}].\text{saldo} \ge \text{Total}$.

Jika seluruh kondisi terpenuhi, status dimutasi:
$$S[T.\text{pengirim}].\text{saldo} \leftarrow S[T.\text{pengirim}].\text{saldo} - (T.\text{jumlah} + T.\text{biaya})$$
$$S[T.\text{pengirim}].\text{nonce} \leftarrow T.\text{nonce}$$
$$S[T.\text{penerima}].\text{saldo} \leftarrow S[T.\text{penerima}].\text{saldo} + T.\text{jumlah}$$

---

## 4. Invariant Sistem (Kondisi yang Tidak Boleh Pernah Dilanggar)

Sistem wajib mempertahankan invariant berikut setiap saat:
1. **Kekekalan Total Koin (*Conservation of Mass*)**:
   $$\sum_{a \in S_{n+1}} S_{n+1}[a].\text{saldo} = \sum_{a \in S_n} S_n[a].\text{saldo} + \text{HADIAH\_BLOK}$$
2. **Non-Negativitas Saldo**:
   $$\forall a \in S, \quad S[a].\text{saldo} \ge 0$$
3. **Monotonisitas Nonce**:
   $$\forall a \in S, \quad \text{nonce baru} > \text{nonce lama}$$
4. **Imutabilitas Sejarah**: Blok yang telah masuk rantai utama tidak dapat diubah tanpa membatalkan seluruh hash setelahnya.

---

## 5. Perangkap Transisi Tidak Sah (Invalid Transition Traps)

Sistem akan mengembalikan galat terstruktur (`GalatBlockchain`) jika terjadi:
- **`SaldoTidakCukup`**: Akun mencoba mengirim koin melebihi saldo yang dimiliki.
- **`NonceTidakSesuai`**: Transaksi dengan nonce yang melompati antrean atau telah dipakai (*Replay Attack*).
- **`TandaTanganTidakSah`**: Kunci publik tidak cocok dengan tanda tangan transaksi.
- **`CoinbaseGanda`**: Terdapat lebih dari 1 transaksi Coinbase dalam 1 blok.
