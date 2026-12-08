# Deployment

Panduan menjalankan NusaChain di luar mesin pengembangan: build rilis, Docker,
dan operasi node.

> **Peringatan.** NusaChain belum siap produksi. Bagian ini menjelaskan cara
> menjalankannya dengan benar secara teknis, bukan pernyataan bahwa aman untuk
> menyimpan nilai.

---

## 1. Build Rilis

### 1.1 Biner node

```bash
cargo build --release
```

Hasil: `target/release/nusachain` (Linux/macOS) atau
`target/release/nusachain.exe` (Windows).

Profil rilis memakai `lto = "thin"` dan `codegen-units = 1`. Build pertama bisa
memakan 8–12 menit; build berikutnya jauh lebih cepat.

### 1.2 Aset web

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked

cd apps/nusachain-web
trunk build --release
```

Hasil ada di `apps/nusachain-web/dist`. Node menyajikannya otomatis dari direktori
itu, atau dari `NUSACHAIN_WEB_DIST` bila diarahkan lain.

### 1.3 Urutan yang benar

Antarmuka harus dibangun **sebelum** node dijalankan. Bila `dist/` tidak ada,
node tetap jalan dan menampilkan halaman panduan build, bukan galat.

---

## 2. Menjalankan

### 2.1 Lokal

```bash
./target/release/nusachain
```

Bawaan: `http://127.0.0.1:3000`, data di `data/nusachain.redb`.

### 2.2 Port lain

```bash
./target/release/nusachain --port 8080
```

Bila port sudah terpakai, node mencoba 20 port berikutnya dan melaporkan port
yang akhirnya dipakai.

### 2.3 Konfigurasi lewat lingkungan

```bash
NUSACHAIN_PORT=3000 \
NUSACHAIN_DATA=/var/lib/nusachain/chain.redb \
NUSACHAIN_BIND=0.0.0.0 \
NUSACHAIN_AUTO_MINING=true \
NUSACHAIN_MINER=<alamat-64-hex> \
NUSACHAIN_FAUCET=false \
RUST_LOG=nusachain=info \
./target/release/nusachain
```

Tabel lengkap variabel ada di [README](../README.md#konfigurasi).

### 2.4 Mode operasi yang disarankan

| Tujuan | Penambang otomatis | Faucet |
| --- | --- | --- |
| Demo lokal | aktif | aktif |
| Node yang dibiarkan menyala | aktif | aktif |
| Uji manual transaksi | nonaktif (`--tanpa-penambang`) | aktif |
| Node "publik" percobaan | nonaktif | **nonaktif** |

---

## 3. Docker

`Dockerfile` memakai build bertahap: satu tahap memasang Trunk dan membangun
wasm, satu tahap membangun biner Rust, dan tahap akhir hanya memuat biner serta
aset.

```bash
docker build -t nusachain:0.2.1 .
docker run --rm -p 3000:3000 -v nusachain-data:/app/data nusachain:0.2.1
```

Dengan Docker Compose:

```bash
docker compose up --build
```

Volume `nusachain-data` menyimpan basis data agar data bertahan saat kontainer
dibuat ulang.

### 3.1 Catatan

- Kontainer mengikat `0.0.0.0` di dalam jaringan kontainer. Itu **bukan** berarti
  aman untuk diekspos langsung ke internet.
- Jangan menaruh kunci privat di dalam image. Dompet pengembangan dibuat saat
  runtime di dalam volume.
- Ukuran image akhir sekitar 120–180 MB tergantung basis.

---

## 4. Menjalankan sebagai Layanan

### 4.1 systemd (Linux)

`/etc/systemd/system/nusachain.service`:

```ini
[Unit]
Description=Node NusaChain
After=network.target

[Service]
Type=simple
User=nusachain
Group=nusachain
WorkingDirectory=/opt/nusachain
Environment=NUSACHAIN_DATA=/var/lib/nusachain/chain.redb
Environment=NUSACHAIN_PORT=3000
Environment=NUSACHAIN_BIND=127.0.0.1
Environment=NUSACHAIN_AUTO_MINING=true
Environment=RUST_LOG=nusachain=info
ExecStart=/opt/nusachain/nusachain
Restart=on-failure
RestartSec=5

# Pengerasan dasar
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/nusachain

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now nusachain
sudo journalctl -u nusachain -f
```

Node menangani `SIGTERM` dengan benar: penambangan dibatalkan, transaksi basis
data diselesaikan, lalu proses keluar. `systemctl stop` aman.

### 4.2 NSSM (Windows)

```powershell
nssm install NusaChain "C:\nusachain\nusachain.exe"
nssm set NusaChain AppDirectory "C:\nusachain"
nssm set NusaChain AppEnvironmentExtra "NUSACHAIN_DATA=C:\nusachain\data\chain.redb"
nssm start NusaChain
```

---

## 5. Reverse Proxy

Node tidak menangani TLS. Untuk akses lewat HTTPS, letakkan di belakang proxy.

### 5.1 Nginx

```nginx
server {
    listen 443 ssl http2;
    server_name explorer.contoh.id;

    ssl_certificate     /etc/letsencrypt/live/explorer.contoh.id/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/explorer.contoh.id/privkey.pem;

    client_max_body_size 512k;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }

    # WebSocket butuh header Upgrade.
    location /api/v1/ws {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_read_timeout 3600s;
    }
}
```

`proxy_read_timeout` yang panjang diperlukan agar koneksi WebSocket tidak diputus
saat tidak ada peristiwa.

### 5.2 Catatan pembatasan laju

Pembatas laju NusaChain bekerja per alamat IP **sebagaimana dilihat node**. Di
belakang proxy, semua permintaan tampak berasal dari `127.0.0.1`, sehingga satu
klien bisa menghabiskan kuota bersama. Untuk deployment nyata, batasi laju di
proxy (mis. `limit_req`) atau teruskan IP asli lewat `X-Forwarded-For` dan
sesuaikan pembacaan IP di node.

---

## 6. Operasi

### 6.1 Log

```bash
RUST_LOG=nusachain=debug ./target/release/nusachain
```

| Tingkat | Isi |
| --- | --- |
| `error` | Kegagalan penyimpanan, panic |
| `warn` | Blok ditolak, transaksi tidak sah |
| `info` | Blok baru, status penambang, alamat layanan |
| `debug` | Detail per transaksi dan pemilihan mempool |

### 6.2 Backup

Hentikan node, lalu salin berkas:

```bash
systemctl stop nusachain
cp /var/lib/nusachain/chain.redb /var/backups/chain-$(date +%F).redb
systemctl start nusachain
```

Menyalin saat node berjalan bisa menghasilkan berkas tidak konsisten. Bila butuh
backup tanpa henti, gunakan snapshot tingkat sistem berkas.

### 6.3 Pemulihan

```bash
systemctl stop nusachain
cp /var/backups/chain-2026-12-01.redb /var/lib/nusachain/chain.redb
systemctl start nusachain
```

Node memvalidasi ulang seluruh rantai saat start. Bila berkas rusak, node berhenti
dengan pesan yang menyebut blok bermasalah.

### 6.4 Membangun ulang indeks

Bila saldo atau daftar transaksi tampak tidak konsisten:

```bash
systemctl stop nusachain
/opt/nusachain/nusachain --bangun-ulang-indeks --tanpa-penambang
systemctl start nusachain
```

Tabel `blok` tidak disentuh; hanya indeks turunan yang dibangun ulang.

---

## 7. Daftar Periksa Sebelum Mengekspos ke Internet

- [ ] `NUSACHAIN_FAUCET=false`
- [ ] `NUSACHAIN_BIND=127.0.0.1` dan akses hanya lewat reverse proxy
- [ ] TLS aktif dengan sertifikat sah
- [ ] Pembatasan laju di proxy
- [ ] Backup terjadwal dan **diuji** pemulihannya
- [ ] `KESULITAN_MAKSIMUM` dinaikkan
- [ ] Autentikasi untuk endpoint tulis
- [ ] Pemantauan uptime dan log
- [ ] Audit kode oleh pihak ketiga

Lihat juga [KEAMANAN.md](KEAMANAN.md#5-daftar-periksa-sebelum-menjalankan-di-jaringan).
