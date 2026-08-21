# Script Verifikasi Konsensus Mandiri & Pengujian Otomatis NusaChain
# Jalankan di PowerShell: .\scripts\verifikasi_konsensus.ps1

Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host " Memulai Verifikasi Konsensus & Rangkaian Uji NusaChain" -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan

# 1. Format & Linting
Write-Host "`n[1/4] Memeriksa Kerapian Kode (Clippy)..." -ForegroundColor Yellow
cargo clippy -- -D warnings
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ GAGAL: Ditemukan peringatan/kesalahan linter!" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Linter Bersih!" -ForegroundColor Green

# 2. Pengujian Unit & Integrasi
Write-Host "`n[2/4] Menjalankan Pengujian Unit & Integrasi..." -ForegroundColor Yellow
cargo test -- --nocapture
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ GAGAL: Unit test gagal dieksekusi!" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Seluruh Unit Test Berhasil Lolos!" -ForegroundColor Green

# 3. Uji Deterministik Vektor
Write-Host "`n[3/4] Memvalidasi Vektor Uji Kriptografi & Genesis..." -ForegroundColor Yellow
cargo test --test uji_vektor_deterministik
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ GAGAL: Vektor uji tidak cocok dengan spesifikasi!" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Vektor Uji Deterministik Sesuai Presisi!" -ForegroundColor Green

# 4. Uji Adversarial & Serangan Kriptografis
Write-Host "`n[4/4] Menjalankan Uji Serangan Adversarial & Manipulasi..." -ForegroundColor Yellow
cargo test --test uji_serangan_kriptografis
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ GAGAL: Sistem rentan terhadap manipulasi!" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Sistem Kebal terhadap Uji Serangan Manipulasi!" -ForegroundColor Green

Write-Host "`n=====================================================" -ForegroundColor Cyan
Write-Host " SEMUA VERIFIKASI KONSENSUS BERHASIL 100% (READY)" -ForegroundColor Green
Write-Host "=====================================================" -ForegroundColor Cyan
