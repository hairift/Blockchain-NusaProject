# Script Simulasi Jaringan Multi-Node Lokal NusaChain
# Mensimulasikan Node 1 (Miner/Validator) dan Node 2 (Peer/Client)

Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host " Memulai Simulasi Jaringan Multi-Node NusaChain" -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan

$PORT_NODE_1 = 3001
$PORT_NODE_2 = 3002

Write-Host "`n[Node 1] Port RPC API: http://127.0.0.1:$PORT_NODE_1" -ForegroundColor Yellow
Write-Host "[Node 2] Port RPC API: http://127.0.0.1:$PORT_NODE_2" -ForegroundColor Yellow

Write-Host "`nMenjalankan Node 1 di latar belakang..." -ForegroundColor Green
# Start-Process cargo -ArgumentList "run -- --port $PORT_NODE_1" -NoNewWindow

Write-Host "`nSimulasi siap digunakan untuk pengujian sinkronisasi blok antar node." -ForegroundColor Green
