//! Buku besar berbasis akun (*account-based ledger state*).
//!
//! Buku besar menyimpan saldo dan nonce setiap akun, lalu menerapkan transaksi
//! secara atomik. Bila satu transaksi pada sebuah blok gagal, seluruh blok
//! dibatalkan dan status sebelumnya dipertahankan.
//!
//! # Invarian
//!
//! * Saldo tidak pernah negatif (direpresentasikan `u64`, jadi tidak mungkin).
//! * Nonce akun hanya bertambah satu per transaksi yang berhasil.
//! * Total suplai koin hanya bertambah melalui transaksi penerbitan
//!   (hadiah penambang, faucet, genesis).
//! * Biaya transaksi tidak pernah hilang: biaya masuk ke penambang melalui
//!   transaksi hadiah pada blok yang sama.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::blok::Blok;
use crate::dompet::verifikasi_tanda_tangan_transaksi;
use crate::galat::GalatBlockchain;
use crate::konstanta::hadiah_pada_tinggi;
use crate::transaksi::{JenisTransaksi, Transaksi};

/// Data satu akun pada buku besar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Akun {
    /// Saldo dalam satuan terkecil NUSA.
    pub saldo: u64,
    /// Nonce transaksi keluar terakhir yang sudah dikonfirmasi.
    pub nonce_terakhir: u64,
    /// Jumlah transaksi keluar yang pernah dikonfirmasi.
    pub jumlah_transaksi_keluar: u64,
    /// Jumlah transaksi masuk yang pernah dikonfirmasi.
    pub jumlah_transaksi_masuk: u64,
}

impl Akun {
    /// Akun baru dengan saldo nol.
    pub fn kosong() -> Self {
        Self {
            saldo: 0,
            nonce_terakhir: 0,
            jumlah_transaksi_keluar: 0,
            jumlah_transaksi_masuk: 0,
        }
    }
}

/// Mesin status buku besar.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatusBukuBesar {
    /// Pemetaan alamat → akun.
    pub buku_besar: HashMap<String, Akun>,
}

impl StatusBukuBesar {
    /// Buku besar kosong.
    pub fn baru() -> Self {
        Self {
            buku_besar: HashMap::new(),
        }
    }

    /// Saldo sebuah alamat (0 bila belum pernah terlibat transaksi).
    pub fn ambil_saldo(&self, alamat: &str) -> u64 {
        self.buku_besar.get(alamat).map(|a| a.saldo).unwrap_or(0)
    }

    /// Nonce terakhir sebuah alamat.
    pub fn ambil_nonce(&self, alamat: &str) -> u64 {
        self.buku_besar
            .get(alamat)
            .map(|a| a.nonce_terakhir)
            .unwrap_or(0)
    }

    /// Data akun lengkap bila sudah terdaftar.
    pub fn ambil_akun(&self, alamat: &str) -> Option<&Akun> {
        self.buku_besar.get(alamat)
    }

    /// Jumlah akun yang pernah terlibat transaksi.
    pub fn jumlah_akun(&self) -> usize {
        self.buku_besar.len()
    }

    /// Total koin yang beredar, dijumlahkan dari seluruh saldo.
    pub fn total_suplai(&self) -> u64 {
        self.buku_besar
            .values()
            .fold(0u64, |akumulasi, akun| akumulasi.saturating_add(akun.saldo))
    }

    /// Memvalidasi transaksi terhadap status buku besar saat ini.
    ///
    /// Untuk transaksi transfer, nonce yang diharapkan adalah
    /// `nonce_terakhir + 1`. Transaksi penerbitan selalu lolos pemeriksaan
    /// saldo karena tidak mendebit siapa pun.
    pub fn validasi_transaksi(&self, transaksi: &Transaksi) -> Result<(), GalatBlockchain> {
        transaksi.validasi_bentuk()?;

        if transaksi.jenis.adalah_penerbitan() {
            return Ok(());
        }

        self.validasi_transfer(transaksi, self.ambil_nonce(&transaksi.pengirim) + 1)
    }

    /// Memvalidasi transaksi transfer dengan nonce yang diharapkan ditentukan
    /// pemanggil.
    ///
    /// Dipakai mempool untuk menerima beberapa transaksi berurutan dari satu
    /// pengirim sebelum blok ditambang.
    pub fn validasi_transfer(
        &self,
        transaksi: &Transaksi,
        nonce_diharapkan: u64,
    ) -> Result<(), GalatBlockchain> {
        transaksi.validasi_bentuk()?;

        if transaksi.jenis != JenisTransaksi::Transfer {
            return Ok(());
        }

        // 1. Tanda tangan digital wajib sah.
        if !verifikasi_tanda_tangan_transaksi(transaksi)? {
            return Err(GalatBlockchain::TandaTanganTidakSah {
                hash_transaksi: transaksi.hash.clone(),
            });
        }

        // 2. Nonce harus berurutan untuk mencegah pengulangan transaksi.
        if transaksi.nonce != nonce_diharapkan {
            return Err(GalatBlockchain::NonceTidakSesuai {
                pengirim: transaksi.pengirim.clone(),
                diharapkan: nonce_diharapkan,
                ditemukan: transaksi.nonce,
            });
        }

        // 3. Saldo harus cukup untuk nilai transfer ditambah biaya.
        let total_dibutuhkan = transaksi.total_debit()?;
        let saldo = self.ambil_saldo(&transaksi.pengirim);

        if saldo < total_dibutuhkan {
            return Err(GalatBlockchain::SaldoTidakCukup {
                alamat: transaksi.pengirim.clone(),
                saldo,
                dibutuhkan: total_dibutuhkan,
            });
        }

        Ok(())
    }

    /// Menerapkan satu transaksi ke buku besar setelah memvalidasinya.
    ///
    /// Untuk transaksi transfer, validasi mencakup tanda tangan, nonce, dan saldo.
    pub fn terapkan_transaksi(&mut self, transaksi: &Transaksi) -> Result<(), GalatBlockchain> {
        self.validasi_transaksi(transaksi)?;
        self.terapkan_tanpa_validasi(transaksi)
    }

    /// Mutator tingkat rendah yang **tidak** memvalidasi transaksi.
    ///
    /// Hanya dipanggil dari [`StatusBukuBesar::terapkan_blok`] dan dari
    /// [`StatusBukuBesar::terapkan_transaksi`] setelah validasi dilakukan.
    fn terapkan_tanpa_validasi(&mut self, transaksi: &Transaksi) -> Result<(), GalatBlockchain> {
        if transaksi.jenis.adalah_penerbitan() {
            let akun = self
                .buku_besar
                .entry(transaksi.penerima.clone())
                .or_insert_with(Akun::kosong);
            akun.saldo = akun.saldo.checked_add(transaksi.jumlah).ok_or_else(|| {
                GalatBlockchain::AritmatikaTidakValid {
                    konteks: format!("saldo penerima {}", transaksi.penerima),
                }
            })?;
            akun.jumlah_transaksi_masuk = akun.jumlah_transaksi_masuk.saturating_add(1);
            return Ok(());
        }

        let total_debit = transaksi.total_debit()?;

        let pengirim = self
            .buku_besar
            .entry(transaksi.pengirim.clone())
            .or_insert_with(Akun::kosong);
        pengirim.saldo = pengirim.saldo.checked_sub(total_debit).ok_or_else(|| {
            GalatBlockchain::AritmatikaTidakValid {
                konteks: format!("debit pengirim {}", transaksi.pengirim),
            }
        })?;
        pengirim.nonce_terakhir = transaksi.nonce;
        pengirim.jumlah_transaksi_keluar = pengirim.jumlah_transaksi_keluar.saturating_add(1);

        let penerima = self
            .buku_besar
            .entry(transaksi.penerima.clone())
            .or_insert_with(Akun::kosong);
        penerima.saldo = penerima
            .saldo
            .checked_add(transaksi.jumlah)
            .ok_or_else(|| GalatBlockchain::AritmatikaTidakValid {
                konteks: format!("saldo penerima {}", transaksi.penerima),
            })?;
        penerima.jumlah_transaksi_masuk = penerima.jumlah_transaksi_masuk.saturating_add(1);

        Ok(())
    }

    /// Menerapkan seluruh transaksi sebuah blok secara atomik.
    ///
    /// Urutan pemrosesan: seluruh transaksi transfer terlebih dahulu (sambil
    /// mengakumulasi biaya), lalu transaksi hadiah penambang. Urutan ini dipakai
    /// karena batas hadiah bergantung pada total biaya blok.
    ///
    /// Bila salah satu transaksi gagal, `self` tidak berubah sama sekali.
    pub fn terapkan_blok(&mut self, blok: &Blok) -> Result<(), GalatBlockchain> {
        let mut sementara = self.clone();
        let mut total_biaya: u64 = 0;

        for transaksi in &blok.daftar_transaksi {
            if transaksi.apakah_coinbase() {
                continue;
            }

            sementara.validasi_transaksi(transaksi)?;
            sementara.terapkan_tanpa_validasi(transaksi)?;

            total_biaya = total_biaya
                .checked_add(transaksi.biaya_transaksi)
                .ok_or_else(|| GalatBlockchain::AritmatikaTidakValid {
                    konteks: format!("total biaya blok #{}", blok.indeks),
                })?;
        }

        if let Some(hadiah) = blok.transaksi_hadiah() {
            let batas = hadiah_pada_tinggi(blok.indeks)
                .checked_add(total_biaya)
                .ok_or_else(|| GalatBlockchain::AritmatikaTidakValid {
                    konteks: format!("batas hadiah blok #{}", blok.indeks),
                })?;

            if hadiah.jumlah > batas {
                return Err(GalatBlockchain::CoinbaseMelebihiHadiah {
                    indeks: blok.indeks,
                    jumlah: hadiah.jumlah,
                    batas,
                });
            }

            sementara.terapkan_tanpa_validasi(hadiah)?;
        }

        *self = sementara;
        Ok(())
    }
}

#[cfg(test)]
mod uji_status {
    use super::*;
    use crate::dompet::Dompet;

    /// Memberi saldo awal melalui transaksi penerbitan faucet.
    fn beri_saldo(status: &mut StatusBukuBesar, alamat: &str, jumlah: u64) {
        let transaksi = Transaksi::buat_faucet(alamat, jumlah, 1_700_000_000);
        status
            .terapkan_transaksi(&transaksi)
            .expect("penerbitan harus berhasil");
    }

    #[test]
    fn penerbitan_menambah_saldo() {
        let mut status = StatusBukuBesar::baru();
        beri_saldo(&mut status, &"a".repeat(64), 1_000);

        assert_eq!(status.ambil_saldo(&"a".repeat(64)), 1_000);
        assert_eq!(status.total_suplai(), 1_000);
    }

    #[test]
    fn transfer_mendebit_biaya_dan_menambah_nonce() {
        let mut status = StatusBukuBesar::baru();
        let alice = Dompet::buat_baru();
        let bob = Dompet::buat_baru();

        beri_saldo(&mut status, &alice.alamat_hex(), 1_000);

        let mut transaksi =
            Transaksi::buat_transfer(alice.alamat_hex(), bob.alamat_hex(), 400, 25, 1);
        alice.tanda_tangani(&mut transaksi).expect("tanda tangan");

        status
            .terapkan_transaksi(&transaksi)
            .expect("transfer harus berhasil");

        assert_eq!(status.ambil_saldo(&alice.alamat_hex()), 575);
        assert_eq!(status.ambil_saldo(&bob.alamat_hex()), 400);
        assert_eq!(status.ambil_nonce(&alice.alamat_hex()), 1);
    }

    #[test]
    fn saldo_tidak_cukup_ditolak() {
        let mut status = StatusBukuBesar::baru();
        let alice = Dompet::buat_baru();

        beri_saldo(&mut status, &alice.alamat_hex(), 100);

        let mut transaksi = Transaksi::buat_transfer(alice.alamat_hex(), "b".repeat(64), 500, 1, 1);
        alice.tanda_tangani(&mut transaksi).expect("tanda tangan");

        assert!(matches!(
            status.terapkan_transaksi(&transaksi),
            Err(GalatBlockchain::SaldoTidakCukup { .. })
        ));
    }

    #[test]
    fn pengulangan_nonce_ditolak() {
        let mut status = StatusBukuBesar::baru();
        let alice = Dompet::buat_baru();
        let bob = Dompet::buat_baru();

        beri_saldo(&mut status, &alice.alamat_hex(), 1_000);

        let mut pertama = Transaksi::buat_transfer(alice.alamat_hex(), bob.alamat_hex(), 10, 1, 1);
        alice.tanda_tangani(&mut pertama).expect("tanda tangan");
        status.terapkan_transaksi(&pertama).expect("pertama sah");

        // Transaksi identik diputar ulang: nonce 1 sudah terpakai.
        let mut ulang = Transaksi::buat_transfer(alice.alamat_hex(), bob.alamat_hex(), 10, 1, 1);
        alice.tanda_tangani(&mut ulang).expect("tanda tangan");

        assert!(matches!(
            status.terapkan_transaksi(&ulang),
            Err(GalatBlockchain::NonceTidakSesuai { .. })
        ));
    }

    #[test]
    fn tanda_tangan_palsu_ditolak() {
        let mut status = StatusBukuBesar::baru();
        let alice = Dompet::buat_baru();
        let penyerang = Dompet::buat_baru();

        beri_saldo(&mut status, &alice.alamat_hex(), 1_000);

        let mut transaksi = Transaksi::buat_transfer(alice.alamat_hex(), "b".repeat(64), 500, 1, 1);
        penyerang
            .tanda_tangani(&mut transaksi)
            .expect("tanda tangan");

        assert!(matches!(
            status.terapkan_transaksi(&transaksi),
            Err(GalatBlockchain::TandaTanganTidakSah { .. })
        ));
    }

    #[test]
    fn blok_gagal_tidak_mengubah_status() {
        let mut status = StatusBukuBesar::baru();
        let alice = Dompet::buat_baru();

        beri_saldo(&mut status, &alice.alamat_hex(), 100);
        let suplai_awal = status.total_suplai();

        // Blok berisi transfer yang jelas tidak sah (saldo tidak cukup).
        let mut transaksi =
            Transaksi::buat_transfer(alice.alamat_hex(), "b".repeat(64), 5_000, 1, 1);
        alice.tanda_tangani(&mut transaksi).expect("tanda tangan");

        let blok = Blok::buat_blok_baru(
            1,
            "0".repeat(64),
            vec![
                Transaksi::buat_hadiah(1, &"c".repeat(64), hadiah_pada_tinggi(1)),
                transaksi,
            ],
            3,
            0,
            1_700_000_010,
        );

        assert!(status.terapkan_blok(&blok).is_err());
        assert_eq!(
            status.total_suplai(),
            suplai_awal,
            "status harus utuh setelah blok gagal"
        );
    }

    #[test]
    fn biaya_masuk_ke_penambang() {
        let mut status = StatusBukuBesar::baru();
        let alice = Dompet::buat_baru();
        let penambang = "c".repeat(64);

        beri_saldo(&mut status, &alice.alamat_hex(), 10_000);

        let mut transaksi =
            Transaksi::buat_transfer(alice.alamat_hex(), "b".repeat(64), 1_000, 250, 1);
        alice.tanda_tangani(&mut transaksi).expect("tanda tangan");

        let hadiah = hadiah_pada_tinggi(1);
        let blok = Blok::buat_blok_baru(
            1,
            "0".repeat(64),
            vec![Transaksi::buat_hadiah(1, &penambang, hadiah + 250), transaksi],
            3,
            0,
            1_700_000_010,
        );

        status.terapkan_blok(&blok).expect("blok harus sah");

        assert_eq!(
            status.ambil_saldo(&penambang),
            hadiah + 250,
            "penambang menerima hadiah ditambah biaya"
        );
    }
}
