use thiserror::Error;

/// Tipe galat (error) terstruktur untuk seluruh operasi pada sistem blockchain NusaChain.
#[derive(Error, Debug, PartialEq, Eq, Clone)]
pub enum GalatBlockchain {
    #[error("Hash blok tidak valid: diharapkan berawalan {diharapkan}, namun ditemukan {ditemukan}")]
    HashTidakValid {
        diharapkan: String,
        ditemukan: String,
    },

    #[error("Hash sebelumnya tidak cocok pada blok indeks {indeks}: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    HashSebelumnyaTidakCocok {
        indeks: u64,
        diharapkan: String,
        ditemukan: String,
    },

    #[error("Indeks blok tidak berurutan: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    IndeksTidakBerurutan {
        diharapkan: u64,
        ditemukan: u64,
    },

    #[error("Bukti kerja (Proof of Work) tidak memenuhi tingkat kesulitan {tingkat_kesulitan}")]
    BuktiKerjaTidakValid {
        tingkat_kesulitan: u32,
    },

    #[error("Saldo tidak mencukupi untuk alamat {alamat}: saldo saat ini {saldo}, dibutuhkan {dibutuhkan}")]
    SaldoTidakCukup {
        alamat: String,
        saldo: u64,
        dibutuhkan: u64,
    },

    #[error("Nonce transaksi tidak sesuai untuk pengirim {pengirim}: diharapkan {diharapkan}, ditemukan {ditemukan}")]
    NonceTidakSesuai {
        pengirim: String,
        diharapkan: u64,
        ditemukan: u64,
    },

    #[error("Tanda tangan digital tidak valid pada transaksi {hash_transaksi}")]
    TandaTanganTidakSah {
        hash_transaksi: String,
    },

    #[error("Format kunci publik atau heksadesimal tidak valid: {pesan}")]
    FormatKunciTidakValid {
        pesan: String,
    },

    #[error("Transaksi Coinbase ganda atau tidak sah ditemukan pada blok {indeks}")]
    CoinbaseTidakSah {
        indeks: u64,
    },

    #[error("Transaksi sudah ada di dalam antrean mempool: {hash_transaksi}")]
    TransaksiSudahAda {
        hash_transaksi: String,
    },

    #[error("Gagal melakukan serialisasi atau deserialisasi data: {pesan}")]
    GalatSerialisasi {
        pesan: String,
    },
}
