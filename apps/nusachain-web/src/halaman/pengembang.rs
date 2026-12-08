//! Portal pengembang: rujukan endpoint yang benar-benar tersedia pada node.

use leptos::prelude::*;

use crate::api;
use crate::komponen::elemen::{Kartu, KepalaHalaman, KepalaKartu, Lencana, Pemberitahuan, Tautan};
use crate::komponen::ikon::{self, Ikon};

/// Satu baris rujukan endpoint.
struct Endpoint {
    /// Metode HTTP.
    metode: &'static str,
    /// Jalur relatif terhadap akar API.
    jalur: &'static str,
    /// Keterangan singkat.
    ket: &'static str,
}

/// Daftar endpoint baca.
const ENDPOINT_BACA: &[Endpoint] = &[
    Endpoint {
        metode: "GET",
        jalur: "/health",
        ket: "Status layanan, versi, dan jumlah pelanggan realtime",
    },
    Endpoint {
        metode: "GET",
        jalur: "/ringkasan",
        ket: "Ringkasan rantai: tinggi, suplai, kesulitan, mempool",
    },
    Endpoint {
        metode: "GET",
        jalur: "/jaringan",
        ket: "Statistik node lengkap termasuk jalur basis data",
    },
    Endpoint {
        metode: "GET",
        jalur: "/aktivitas?jam=24",
        ket: "Jumlah transaksi dan blok per jam",
    },
    Endpoint {
        metode: "GET",
        jalur: "/blok?halaman=1&per_halaman=20",
        ket: "Daftar blok terbaru dengan paginasi",
    },
    Endpoint {
        metode: "GET",
        jalur: "/blok/:tinggi",
        ket: "Header blok beserta seluruh transaksinya",
    },
    Endpoint {
        metode: "GET",
        jalur: "/blok/:tinggi/bukti/:posisi",
        ket: "Bukti inklusi Merkle untuk satu transaksi",
    },
    Endpoint {
        metode: "GET",
        jalur: "/transaksi?halaman=1&per_halaman=20",
        ket: "Daftar transaksi terkonfirmasi",
    },
    Endpoint {
        metode: "GET",
        jalur: "/transaksi/:hash",
        ket: "Detail transaksi beserta posisi bloknya",
    },
    Endpoint {
        metode: "GET",
        jalur: "/akun/:alamat",
        ket: "Saldo, nonce, dan riwayat transaksi akun",
    },
    Endpoint {
        metode: "GET",
        jalur: "/mempool",
        ket: "Isi antrean transaksi yang belum ditambang",
    },
    Endpoint {
        metode: "GET",
        jalur: "/cari?q=:kueri",
        ket: "Pencarian global blok, transaksi, atau akun",
    },
    Endpoint {
        metode: "GET",
        jalur: "/openapi.json",
        ket: "Skema OpenAPI 3.1 untuk seluruh endpoint",
    },
];

/// Daftar endpoint tulis.
const ENDPOINT_TULIS: &[Endpoint] = &[
    Endpoint {
        metode: "POST",
        jalur: "/transaksi",
        ket: "Mengirim transaksi yang sudah ditandatangani ke mempool",
    },
    Endpoint {
        metode: "POST",
        jalur: "/faucet",
        ket: "Mengklaim koin uji coba testnet (jeda 60 detik per alamat)",
    },
    Endpoint {
        metode: "POST",
        jalur: "/tambang",
        ket: "Menambang satu blok (kendali node, khusus pengembangan)",
    },
    Endpoint {
        metode: "POST",
        jalur: "/tambang/batal",
        ket: "Membatalkan proses tambang yang sedang berjalan",
    },
    Endpoint {
        metode: "POST",
        jalur: "/penambangan-otomatis",
        ket: "Mengaktifkan penambang otomatis node",
    },
    Endpoint {
        metode: "WS",
        jalur: "/ws",
        ket: "Langganan peristiwa realtime",
    },
];

/// Contoh permintaan dengan curl.
const CONTOH_CURL: &str = r#"# Ringkasan rantai
curl -s http://127.0.0.1:3000/api/v1/ringkasan

# Detail blok nomor 7
curl -s http://127.0.0.1:3000/api/v1/blok/7

# Mengirim transaksi (badan sesuai struct Transaksi)
curl -s -X POST http://127.0.0.1:3000/api/v1/transaksi \
  -H "content-type: application/json" \
  -d @transaksi.json"#;

/// Contoh pemakaian dari JavaScript.
const CONTOH_JS: &str = r#"const akar = "/api/v1";

const ringkasan = await fetch(`${akar}/ringkasan`).then((r) => r.json());
if (!ringkasan.sukses) throw new Error(ringkasan.galat.pesan);

console.log(ringkasan.data.tinggi, ringkasan.data.total_suplai);"#;

/// Contoh berlangganan peristiwa realtime.
const CONTOH_WS: &str = r#"const soket = new WebSocket(`ws://${location.host}/api/v1/ws`);

soket.onmessage = (pesan) => {
  const peristiwa = JSON.parse(pesan.data);
  switch (peristiwa.jenis) {
    case "terhubung":      console.log("tinggi awal", peristiwa.tinggi); break;
    case "blok_baru":      console.log("blok", peristiwa.blok.indeks); break;
    case "transaksi_baru": console.log("tx masuk mempool"); break;
    case "tertinggal":     console.log("klien tertinggal, muat ulang data"); break;
  }
};"#;

/// Bentuk amplop respons.
const CONTOH_AMPLOP: &str = r#"{
  "sukses": true,
  "data": { "...": "..." },
  "meta": { "halaman": 1, "per_halaman": 20, "total": 42, "total_halaman": 3 },
  "galat": null
}"#;

/// Bentuk galat.
const CONTOH_GALAT: &str = r#"{
  "sukses": false,
  "data": null,
  "meta": null,
  "galat": {
    "kode": "SALDO_TIDAK_CUKUP",
    "pesan": "Saldo pengirim tidak mencukupi untuk nilai dan biaya transaksi."
  }
}"#;

/// Satu baris tabel endpoint.
fn baris_endpoint(endpoint: &'static Endpoint) -> impl IntoView {
    let kelas_metode = match endpoint.metode {
        "POST" => "metode post",
        "WS" => "metode ws",
        _ => "metode get",
    };

    view! {
        <div class="endpoint">
            <span class=kelas_metode>{endpoint.metode}</span>
            <span class="endpoint-jalur">{endpoint.jalur}</span>
            <span class="endpoint-ket">{endpoint.ket}</span>
        </div>
    }
}

/// Portal pengembang.
#[component]
pub fn HalamanPengembang() -> impl IntoView {
    let baca = ENDPOINT_BACA.iter().map(baris_endpoint).collect_view();
    let tulis = ENDPOINT_TULIS.iter().map(baris_endpoint).collect_view();

    // Batas laju dibaca dari node agar keterangan di halaman ini tidak menebak.
    let indeks = LocalResource::new(|| async { api::indeks_api().await });
    let batas_tulis = move || {
        indeks
            .get()
            .and_then(|hasil| hasil.ok())
            .map(|data| data.batas_tulis_per_menit.to_string())
            .unwrap_or_else(|| "—".to_string())
    };

    view! {
        <KepalaHalaman
            judul="Portal Pengembang"
            keterangan="Rujukan API yang dijalankan node ini. Semua contoh di bawah memakai endpoint yang sama dengan yang dipakai antarmuka."
        >
            <Tautan jalur="/api/v1/openapi.json" kelas="tombol tombol-hantu tombol-kecil">
                <Ikon jalur=ikon::UNDUH ukuran=14 />
                <span>"OpenAPI JSON"</span>
            </Tautan>
        </KepalaHalaman>

        <Pemberitahuan jenis="info">
            <strong>"Akar API: " </strong>
            <code>"/api/v1"</code>
            " — semua respons memakai amplop yang sama, dengan `sukses`, `data`, `meta`, dan `galat`. Endpoint baca tidak dibatasi; endpoint tulis dibatasi "
            {batas_tulis}
            " permintaan per menit per alamat IP."
        </Pemberitahuan>

        <div class="grid-2" style="margin-top: 16px">
            <Kartu>
                <KepalaKartu judul="Endpoint baca" ikon=ikon::BUKU>
                    <Lencana jenis="netral">{ENDPOINT_BACA.len().to_string()}</Lencana>
                </KepalaKartu>
                <div class="kartu-isi rapat">{baca}</div>
            </Kartu>

            <Kartu>
                <KepalaKartu judul="Endpoint tulis dan realtime" ikon=ikon::TERMINAL>
                    <Lencana jenis="aksen">{ENDPOINT_TULIS.len().to_string()}</Lencana>
                </KepalaKartu>
                <div class="kartu-isi rapat">{tulis}</div>
            </Kartu>
        </div>

        <div class="grid-2" style="margin-top: 16px">
            <Kartu>
                <KepalaKartu judul="Contoh dengan curl" ikon=ikon::TERMINAL>{""}</KepalaKartu>
                <div class="kartu-isi">
                    <div class="kode">{CONTOH_CURL}</div>
                </div>
            </Kartu>

            <Kartu>
                <KepalaKartu judul="Contoh dengan JavaScript" ikon=ikon::PENGEMBANG>{""}</KepalaKartu>
                <div class="kartu-isi">
                    <div class="kode">{CONTOH_JS}</div>
                </div>
            </Kartu>
        </div>

        <div class="grid-2" style="margin-top: 16px">
            <Kartu>
                <KepalaKartu judul="Amplop respons" ikon=ikon::LAPISAN>{""}</KepalaKartu>
                <div class="kartu-isi tumpuk">
                    <div class="kode">{CONTOH_AMPLOP}</div>
                    <p class="redup">
                        "`meta` hanya terisi pada endpoint berpaginasi. `galat` hanya terisi ketika `sukses` bernilai false."
                    </p>
                </div>
            </Kartu>

            <Kartu>
                <KepalaKartu judul="Bentuk galat" ikon=ikon::GALAT>{""}</KepalaKartu>
                <div class="kartu-isi tumpuk">
                    <div class="kode">{CONTOH_GALAT}</div>
                    <p class="redup">
                        "Kode galat bersifat stabil dan boleh dipakai untuk bercabang di klien. Pesan dapat berubah tanpa mengurangi kompatibilitas."
                    </p>
                </div>
            </Kartu>
        </div>

        <div style="margin-top: 16px">
            <Kartu>
                <KepalaKartu judul="Peristiwa realtime" ikon=ikon::SAMBUNGAN>
                    <Lencana jenis="info">"WebSocket"</Lencana>
                </KepalaKartu>
                <div class="kartu-isi tumpuk">
                    <p class="redup">
                        "Node mengirim ping setiap 25 detik. Bila klien tertinggal, node mengirim peristiwa "
                        <code>"tertinggal"</code>
                        " agar klien memuat ulang datanya alih-alih menumpuk antrean."
                    </p>
                    <div class="kode">{CONTOH_WS}</div>
                </div>
            </Kartu>
        </div>

        <div style="margin-top: 16px">
            <Kartu>
                <KepalaKartu judul="Catatan keamanan" ikon=ikon::PERINGATAN>
                    <Lencana jenis="peringatan">"baca sebelum publikasi"</Lencana>
                </KepalaKartu>
                <div class="kartu-isi tumpuk">
                    <p>
                        "Endpoint kendali node ("
                        <code>"/tambang"</code>
                        ", "
                        <code>"/tambang/batal"</code>
                        ", "
                        <code>"/penambangan-otomatis"</code>
                        ") saat ini tidak memakai autentikasi karena ditujukan untuk node pengembangan di jaringan lokal. Jangan mengekspos node ini ke internet publik tanpa menambahkan lapisan autentikasi dan pembatasan akses di depannya."
                    </p>
                    <p>
                        "Batas ukuran badan permintaan adalah 256 KB, dan setiap permintaan tulis melewati pembatas laju berbasis token per alamat IP."
                    </p>
                </div>
            </Kartu>
        </div>
    }
}
