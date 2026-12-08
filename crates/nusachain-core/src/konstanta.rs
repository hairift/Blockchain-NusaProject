//! Parameter protokol NusaChain.
//!
//! Semua nilai di modul ini adalah bagian dari aturan konsensus. Mengubah salah
//! satunya akan mengubah hash blok dan membuat rantai lama tidak valid, sehingga
//! perubahan wajib disertai kenaikan [`crate::encoding::VERSI_ENCODING`] atau
//! catatan migrasi pada `docs/KONSENSUS.md`.

/// Jumlah unit terkecil dalam satu koin NUSA (8 angka desimal).
///
/// Seluruh nilai token disimpan sebagai bilangan bulat pada satuan terkecil ini
/// agar tidak pernah terjadi galat pembulatan *floating point*.
pub const UNIT_PER_NUSA: u64 = 100_000_000;

/// Hadiah blok pada era pertama, dinyatakan dalam unit terkecil.
pub const HADIAH_BLOK_AWAL: u64 = 50 * UNIT_PER_NUSA;

/// Setiap berapa blok hadiah blok dibagi dua (halving).
pub const INTERVAL_HALVING: u64 = 210_000;

/// Jumlah blok minimum pada satu jendela penyesuaian kesulitan.
pub const JARAK_RETARGET: u64 = 6;

/// Waktu blok yang ditargetkan, dalam detik.
pub const WAKTU_BLOK_TARGET_DETIK: i64 = 12;

/// Tingkat kesulitan blok genesis (jumlah awalan nol pada hash heksadesimal).
pub const KESULITAN_GENESIS: u32 = 3;

/// Batas bawah tingkat kesulitan yang boleh dipilih algoritma retarget.
pub const KESULITAN_MINIMUM: u32 = 2;

/// Batas atas tingkat kesulitan.
///
/// Nilai ini sengaja konservatif: pada mesin pengembangan, kesulitan di atas 6
/// membuat waktu tambang per blok melampaui beberapa detik sehingga pengalaman
/// *localnet* menjadi buruk.
pub const KESULITAN_MAKSIMUM: u32 = 6;

/// Toleransi selisih waktu blok ke masa depan, dalam detik.
///
/// Blok dengan stempel waktu lebih jauh dari ini ditolak agar penambang tidak
/// dapat memanipulasi retarget kesulitan.
pub const TOLERANSI_WAKTU_MASA_DEPAN_DETIK: i64 = 120;

/// Jumlah transaksi maksimum dalam satu blok.
pub const BATAS_TRANSAKSI_PER_BLOK: usize = 64;

/// Biaya transaksi minimum yang diterima mempool, dalam unit terkecil.
pub const BIAYA_MINIMUM: u64 = 10_000;

/// Kapasitas maksimum antrean mempool.
pub const KAPASITAS_MEMPOOL: usize = 4_096;

/// Umur maksimum transaksi di dalam mempool sebelum dibuang, dalam detik.
pub const UMUR_MEMPOOL_DETIK: i64 = 3_600;

/// Stempel waktu tetap untuk blok genesis agar rantai dapat direproduksi.
pub const WAKTU_GENESIS_UNIX: i64 = 1_700_000_000;

/// Jumlah NUSA yang dibagikan faucet per permintaan (testnet).
pub const JUMLAH_FAUCET: u64 = 100 * UNIT_PER_NUSA;

/// Jeda minimum antar permintaan faucet untuk satu alamat, dalam detik.
pub const JEDA_FAUCET_DETIK: i64 = 60;

/// Menghitung hadiah blok pada ketinggian tertentu dengan aturan halving.
///
/// # Contoh
///
/// ```
/// use nusachain_core::konstanta::{hadiah_pada_tinggi, HADIAH_BLOK_AWAL};
///
/// assert_eq!(hadiah_pada_tinggi(0), HADIAH_BLOK_AWAL);
/// assert_eq!(hadiah_pada_tinggi(210_000), HADIAH_BLOK_AWAL / 2);
/// ```
pub fn hadiah_pada_tinggi(tinggi: u64) -> u64 {
    let era = tinggi / INTERVAL_HALVING;
    // Pergeseran 64 bit atau lebih pada u64 adalah perilaku tidak terdefinisi,
    // sehingga era dibatasi sebelum melakukan shift.
    if era >= 64 {
        return 0;
    }
    HADIAH_BLOK_AWAL >> era
}
