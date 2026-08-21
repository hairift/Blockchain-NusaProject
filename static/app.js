// ==========================================================================
// NusaChain Explorer Frontend Engine (Bespoke Clean Client Logic)
// ==========================================================================

const API_BASE = window.location.origin;
let cacheDaftarBlok = [];

// Inisialisasi event listener saat DOM siap
document.addEventListener('DOMContentLoaded', () => {
    muatDataRantai();
    muatDataMempool();
    
    // Polling background setiap 4 detik untuk update realtime
    setInterval(() => {
        muatDataRantai(false);
        muatDataMempool();
    }, 4000);
});

// Toast Notification Engine
function munculkanToast(pesan, jenis = 'info') {
    const container = document.getElementById('toast-container');
    const toast = document.createElement('div');
    toast.className = `toast ${jenis === 'success' ? 'toast-success' : jenis === 'error' ? 'toast-error' : ''}`;
    
    const iconSvg = jenis === 'success' 
        ? `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-accent"><path d="M20 6 9 17l-5-5"/></svg>`
        : jenis === 'error'
        ? `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-rose"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>`
        : `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>`;

    toast.innerHTML = `${iconSvg}<span>${pesan}</span>`;
    container.appendChild(toast);

    setTimeout(() => {
        toast.style.opacity = '0';
        toast.style.transform = 'translateY(-10px)';
        toast.style.transition = 'all 0.3s ease';
        setTimeout(() => toast.remove(), 300);
    }, 4000);
}

// Mengambil seluruh data rantai blok dari REST API
async function muatDataRantai(tampilkanToastNotif = true) {
    try {
        const res = await fetch(`${API_BASE}/api/rantai`);
        const json = await res.json();

        if (json.sukses && Array.isArray(json.data)) {
            cacheDaftarBlok = json.data;
            renderRantaiBlok(json.data);
            
            // Update Telemetri
            document.getElementById('stat-total-blok').innerText = json.data.length;
            if (json.data.length > 0) {
                const pucuk = json.data[json.data.length - 1];
                document.getElementById('stat-kesulitan').innerText = `${pucuk.tingkat_kesulitan} (${'0'.repeat(pucuk.tingkat_kesulitan)}...)`;
            }

            if (tampilkanToastNotif) {
                munculkanToast('Data rantai blok berhasil disinkronkan', 'success');
            }
        }
    } catch (err) {
        console.error('Gagal mengambil data rantai:', err);
    }
}

// Mengambil antrean transaksi di mempool
async function muatDataMempool() {
    try {
        const res = await fetch(`${API_BASE}/api/mempool`);
        const json = await res.json();
        if (json.sukses && Array.isArray(json.data)) {
            document.getElementById('stat-mempool').innerText = json.data.length;
        }
    } catch (err) {
        console.error('Gagal mengambil mempool:', err);
    }
}

// Render Blok ke dalam UI Flow
function renderRantaiBlok(daftarBlok) {
    const container = document.getElementById('container-rantai-blok');
    if (!daftarBlok || daftarBlok.length === 0) {
        container.innerHTML = '<div class="empty-loader">Belum ada blok yang termuat di dalam rantai.</div>';
        return;
    }

    // Urutkan dari blok pucuk (terbaru) ke Genesis (terlama)
    const blokUrut = [...daftarBlok].reverse();
    
    container.innerHTML = blokUrut.map((blok) => {
        const waktuStr = new Date(blok.waktu_dibuat * 1000).toLocaleString('id-ID', {
            dateStyle: 'medium',
            timeStyle: 'medium'
        });

        const isGenesis = blok.indeks === 0;
        const txCount = blok.daftar_transaksi.length;

        const cuplikanTx = blok.daftar_transaksi.slice(0, 2).map((tx) => {
            if (tx.pengirim === 'COINBASE') {
                return `<div class="tx-row"><span class="tx-coinbase-tag">Coinbase (Reward)</span> <span>+${tx.jumlah} NUSA &rarr; ${tx.penerima.substring(0, 10)}...</span></div>`;
            }
            return `<div class="tx-row"><span>${tx.pengirim.substring(0, 8)}... &rarr; ${tx.penerima.substring(0, 8)}...</span> <span>${tx.jumlah} NUSA</span></div>`;
        }).join('');

        return `
            <div class="block-card ${isGenesis ? 'block-card-genesis' : ''}" onclick="bukaModalDetailBlok(${blok.indeks})">
                <div class="block-top-bar">
                    <div class="block-tag-group">
                        <span class="block-index-badge">BLOK #${blok.indeks}</span>
                        ${isGenesis ? '<span class="badge-pill badge-genesis">Genesis Block</span>' : `<span class="badge-pill">Nonce: ${blok.nonce}</span>`}
                    </div>
                    <span class="block-timestamp">${waktuStr}</span>
                </div>

                <div class="block-details-grid">
                    <div class="block-kv">
                        <span class="kv-label">Hash SHA-256</span>
                        <span class="kv-val-hash">${blok.hash}</span>
                    </div>
                    <div class="block-kv">
                        <span class="kv-label">Hash Sebelumnya (Parent)</span>
                        <span class="kv-val-prev">${blok.hash_sebelumnya}</span>
                    </div>
                </div>

                <div class="block-tx-summary">
                    <div class="kv-label">Daftar Transaksi (${txCount}) &bull; Klik untuk detail</div>
                    ${cuplikanTx || '<div class="tx-row" style="color: var(--text-muted); font-size: 0.72rem;">(Tidak ada transaksi reguler)</div>'}
                </div>
            </div>
        `;
    }).join('');
}

// Eksekusi Penambangan Blok Baru (Proof of Work)
async function eksekusiPenambangan() {
    const inputMiner = document.getElementById('input-alamat-miner');
    const alamatMiner = inputMiner.value.trim();
    const btn = document.getElementById('btn-tambang');
    const btnText = document.getElementById('btn-tambang-text');
    const telemetry = document.getElementById('mining-telemetry');

    if (!alamatMiner) {
        munculkanToast('Harap masukkan alamat dompet penambang!', 'error');
        inputMiner.focus();
        return;
    }

    try {
        btn.disabled = true;
        btnText.innerText = 'Menambang Proof-of-Work...';
        telemetry.classList.remove('hidden');

        const res = await fetch(`${API_BASE}/api/tambang`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ alamat_penambang: alamatMiner })
        });

        const json = await res.json();
        if (json.sukses && json.data) {
            munculkanToast(`Blok #${json.data.indeks} berhasil ditambang (Nonce: ${json.data.nonce})`, 'success');
            muatDataRantai(false);
            muatDataMempool();
            
            // Perbarui otomatis jika akun sedang diperiksa
            const cekAlamat = document.getElementById('input-cek-alamat').value.trim();
            if (cekAlamat === alamatMiner) {
                periksaSaldoAkun();
            }
        } else {
            munculkanToast(`Gagal menambang: ${json.pesan}`, 'error');
        }
    } catch (err) {
        munculkanToast(`Koneksi node terputus: ${err.message}`, 'error');
    } finally {
        telemetry.classList.add('hidden');
        btn.disabled = false;
        btnText.innerText = 'Jalankan Proof-of-Work';
    }
}

// Memeriksa Saldo Akun dari State Ledger
async function periksaSaldoAkun() {
    const inputAlamat = document.getElementById('input-cek-alamat');
    const alamat = inputAlamat.value.trim();
    const hasilCard = document.getElementById('hasil-cek-saldo');

    if (!alamat) {
        munculkanToast('Masukkan alamat dompet yang ingin diperiksa!', 'error');
        inputAlamat.focus();
        return;
    }

    try {
        const res = await fetch(`${API_BASE}/api/saldo/${alamat}`);
        const json = await res.json();

        if (json.sukses && json.data) {
            document.getElementById('hasil-saldo-val').innerText = `${json.data.saldo} NUSA`;
            document.getElementById('hasil-nonce-val').innerText = json.data.nonce;
            document.getElementById('hasil-alamat-val').innerText = json.data.alamat;
            hasilCard.classList.remove('hidden');
            munculkanToast(`Saldo berhasil diperiksa: ${json.data.saldo} NUSA`, 'success');
        } else {
            munculkanToast(`Gagal memeriksa akun: ${json.pesan}`, 'error');
        }
    } catch (err) {
        munculkanToast(`Galat koneksi node: ${err.message}`, 'error');
    }
}

// Generator Dompet Kripto Ed25519
async function bukaModalDompet() {
    try {
        const res = await fetch(`${API_BASE}/api/dompet/baru`, { method: 'POST' });
        const json = await res.json();

        if (json.sukses && json.data) {
            document.getElementById('modal-alamat').value = json.data.alamat_hex;
            document.getElementById('modal-privkey').value = json.data.kunci_privat_hex;
            document.getElementById('modal-dompet').classList.remove('hidden');
        }
    } catch (err) {
        munculkanToast(`Gagal menghasilkan dompet: ${err.message}`, 'error');
    }
}

function tutupModalDompet() {
    document.getElementById('modal-dompet').classList.add('hidden');
}

function gunakanDompetIni() {
    const alamat = document.getElementById('modal-alamat').value;
    document.getElementById('input-alamat-miner').value = alamat;
    document.getElementById('input-cek-alamat').value = alamat;
    tutupModalDompet();
    munculkanToast('Alamat dompet diterapkan ke konsol penambangan & saldo', 'success');
}

function isiMinerContoh() {
    bukaModalDompet();
}

// Modal Detail Blok / Inspector
function bukaModalDetailBlok(indeks) {
    const blok = cacheDaftarBlok.find((b) => b.indeks === indeks);
    if (!blok) return;

    document.getElementById('modal-blok-title').innerText = `Inspektur Blok #${blok.indeks}`;
    document.getElementById('modal-blok-content').innerHTML = `
        <pre><code>${JSON.stringify(blok, null, 2)}</code></pre>
    `;
    document.getElementById('modal-detail-blok').classList.remove('hidden');
}

function tutupModalDetailBlok() {
    document.getElementById('modal-detail-blok').classList.add('hidden');
}

function tutupModalDiLuar(e) {
    if (e.target.classList.contains('modal-backdrop')) {
        e.target.classList.add('hidden');
    }
}

// Salin ke papan klip
function salinTeks(idInput, pesanSukses) {
    const input = document.getElementById(idInput);
    input.select();
    navigator.clipboard.writeText(input.value);
    munculkanToast(pesanSukses || 'Teks berhasil disalin!', 'success');
}
