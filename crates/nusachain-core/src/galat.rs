//! Tipe galat terstruktur untuk seluruh operasi inti NusaChain.
//!
//! Setiap varian membawa konteks yang cukup untuk ditampilkan pada pengguna
//! maupun dicatat pada log tanpa perlu menambahkan string tambahan di lapisan
//! atas. Pemetaan varian ke kode galat API dilakukan di `nusachain-api`.

use thiserror::Error;

/// Galat domain yang dapat muncul dari operasi blok, transaksi, konsensus,
/// buku besar, dan mempool.
#[derive(Error, Debug, PartialEq, Eq, Clone)]
pub enum GalatBlockchain {
    #[error("hash blok tidak valid: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    HashTidakValid {
        diharapkan: String,
        ditemukan: String,
    },

    #[error("hash blok sebelumnya tidak cocok pada blok #{indeks}: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    HashSebelumnyaTidakCocok {
        indeks: u64,
        diharapkan: String,
        ditemukan: String,
    },

    #[error("indeks blok tidak berurutan: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    IndeksTidakBerurutan { diharapkan: u64, ditemukan: u64 },

    #[error("bukti kerja tidak memenuhi tingkat kesulitan {tingkat_kesulitan}")]
    BuktiKerjaTidakValid { tingkat_kesulitan: u32 },

    #[error("tingkat kesulitan blok #{indeks} tidak sesuai aturan retarget: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    KesulitanTidakSesuai {
        indeks: u64,
        diharapkan: u32,
        ditemukan: u32,
    },

    #[error("stempel waktu blok #{indeks} tidak valid: {alasan}")]
    WaktuTidakValid { indeks: u64, alasan: String },

    #[error("akar transaksi (Merkle root) blok #{indeks} tidak cocok dengan daftar transaksi")]
    AkarTransaksiTidakCocok { indeks: u64 },

    #[error("saldo tidak mencukupi untuk {alamat}: saldo {saldo}, dibutuhkan {dibutuhkan}")]
    SaldoTidakCukup {
        alamat: String,
        saldo: u64,
        dibutuhkan: u64,
    },

    #[error("nonce transaksi tidak sesuai untuk {pengirim}: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    NonceTidakSesuai {
        pengirim: String,
        diharapkan: u64,
        ditemukan: u64,
    },

    #[error("tanda tangan digital tidak sah pada transaksi {hash_transaksi}")]
    TandaTanganTidakSah { hash_transaksi: String },

    #[error("format kunci atau heksadesimal tidak valid: {pesan}")]
    FormatKunciTidakValid { pesan: String },

    #[error("transaksi {hash_transaksi} tidak sah: {alasan}")]
    TransaksiTidakSah {
        hash_transaksi: String,
        alasan: String,
    },

    #[error("blok #{indeks} memuat transaksi Coinbase ganda atau tidak pada posisi pertama")]
    CoinbaseTidakSah { indeks: u64 },

    #[error("hadiah Coinbase {jumlah} melebihi batas {batas} pada blok #{indeks}")]
    CoinbaseMelebihiHadiah {
        indeks: u64,
        jumlah: u64,
        batas: u64,
    },

    #[error("transaksi penerbitan koin hanya boleh muncul pada blok genesis, ditemukan pada blok #{indeks}")]
    PenerbitanTidakSah { indeks: u64 },

    #[error("blok #{indeks} memuat {ditemukan} transaksi, melebihi batas {batas}")]
    JumlahTransaksiMelebihiBatas {
        indeks: u64,
        ditemukan: usize,
        batas: usize,
    },

    #[error("transaksi {hash_transaksi} sudah ada di antrean mempool")]
    TransaksiSudahAda { hash_transaksi: String },

    #[error("antrean mempool penuh (kapasitas {kapasitas} transaksi)")]
    MempoolPenuh { kapasitas: usize },

    #[error("biaya transaksi {biaya} di bawah biaya minimum {minimum}")]
    BiayaTerlaluRendah { biaya: u64, minimum: u64 },

    #[error("nonce {nonce} untuk {pengirim} tidak berurutan; transaksi dengan nonce lebih rendah masih menunggu")]
    NonceTidakBerurutan { pengirim: String, nonce: u64 },

    #[error("terjadi luapan atau kekurangan aritmetika pada {konteks}")]
    AritmatikaTidakValid { konteks: String },

    #[error("data biner tidak dapat didekode: {pesan}")]
    EncodingTidakValid { pesan: String },

    #[error("blok genesis tidak sah: {alasan}")]
    GenesisTidakSah { alasan: String },

    #[error("rantai blok kosong sehingga tidak memiliki blok pucuk")]
    RantaiKosong,
}
