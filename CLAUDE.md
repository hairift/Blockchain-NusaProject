# CLAUDE.md: Panduan & Aturan AI untuk NusaChain

File ini berisi instruksi khusus bagi model Claude / Antigravity saat membaca, menulis, atau memperbarui kode pada repositori ini.

## Standar Kode & Konvensi
1. **Bahasa Kode**: Seluruh identifier (nama variabel, fungsi, struct, enum, tipe) WAJIB menggunakan **Bahasa Indonesia** (`snake_case` untuk fungsi/variabel, `PascalCase` untuk tipe).
2. **Komentar**: Wajib menggunakan **Bahasa Indonesia** lengkap dengan penjelasan teknis mendalam.
3. **Penanganan Galat**: Gunakan enum terstruktur `GalatBlockchain` (`thiserror`), hindari penggunaan `.unwrap()`.
4. **Dokumentasi**:
   - Bahasa Indonesia di `DOKUMENTASI.md`
   - Bahasa Inggris di `README.md`
5. **Verifikasi**: Jalankan `cargo test` dan `cargo clippy -- -D warnings` untuk memastikan tidak ada eror atau peringatan.
