//! Antrean transaksi (*mempool*) dengan kebijakan biaya.
//!
//! Mempool menyimpan transaksi yang sudah lolos validasi tetapi belum masuk ke
//! blok. Kebijakan yang diterapkan:
//!
//! * **Deduplikasi** berdasarkan hash transaksi.
//! * **Nonce berurutan** per pengirim, sehingga transaksi dengan nonce yang
//!   belum siap tidak memblokir transaksi lain selamanya.
//! * **Biaya minimum** untuk mencegah spam tanpa biaya.
//! * **Kapasitas terbatas** dengan pengusiran entri berbiaya terendah.
//! * **Kedaluwarsa** agar antrean tidak tumbuh tanpa batas.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::galat::GalatBlockchain;
use crate::konstanta::{BIAYA_MINIMUM, KAPASITAS_MEMPOOL, UMUR_MEMPOOL_DETIK};
use crate::transaksi::Transaksi;

/// Satu entri pada antrean mempool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntriMempool {
    /// Transaksi yang menunggu.
    pub transaksi: Transaksi,
    /// Waktu masuk antrean (detik Unix).
    pub waktu_masuk: i64,
}

/// Antrean transaksi yang belum terkonfirmasi.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mempool {
    /// Daftar entri, diurutkan berdasarkan waktu masuk.
    pub entri: Vec<EntriMempool>,
    /// Kapasitas maksimum antrean.
    pub kapasitas: usize,
    /// Biaya minimum yang diterima.
    pub biaya_minimum: u64,
    /// Umur maksimum entri, dalam detik.
    pub umur_maksimum_detik: i64,
}

impl Default for Mempool {
    fn default() -> Self {
        Self::baru()
    }
}

impl Mempool {
    /// Mempool dengan kebijakan bawaan protokol.
    pub fn baru() -> Self {
        Self {
            entri: Vec::new(),
            kapasitas: KAPASITAS_MEMPOOL,
            biaya_minimum: BIAYA_MINIMUM,
            umur_maksimum_detik: UMUR_MEMPOOL_DETIK,
        }
    }

    /// Mempool dengan kebijakan khusus (dipakai pengujian).
    pub fn dengan_kebijakan(
        kapasitas: usize,
        biaya_minimum: u64,
        umur_maksimum_detik: i64,
    ) -> Self {
        Self {
            entri: Vec::new(),
            kapasitas,
            biaya_minimum,
            umur_maksimum_detik,
        }
    }

    /// Jumlah transaksi yang menunggu.
    pub fn jumlah(&self) -> usize {
        self.entri.len()
    }

    /// `true` bila antrean kosong.
    pub fn kosong(&self) -> bool {
        self.entri.is_empty()
    }

    /// Mencari entri berdasarkan hash transaksi.
    pub fn cari(&self, hash: &str) -> Option<&EntriMempool> {
        self.entri.iter().find(|e| e.transaksi.hash == hash)
    }

    /// Seluruh transaksi pada antrean, tanpa metadata waktu.
    pub fn daftar_transaksi(&self) -> Vec<Transaksi> {
        self.entri.iter().map(|e| e.transaksi.clone()).collect()
    }

    /// Nonce berikutnya yang diharapkan untuk sebuah pengirim, dengan
    /// memperhitungkan transaksi yang sudah ada di antrean.
    ///
    /// Parameter `nonce_terkonfirmasi` berasal dari buku besar.
    pub fn nonce_berikut(&self, pengirim: &str, nonce_terkonfirmasi: u64) -> u64 {
        let mut nonce = nonce_terkonfirmasi;
        loop {
            let berikut = nonce + 1;
            if self
                .entri
                .iter()
                .any(|e| e.transaksi.pengirim == pengirim && e.transaksi.nonce == berikut)
            {
                nonce = berikut;
            } else {
                return berikut;
            }
        }
    }

    /// Menambahkan transaksi ke antrean.
    ///
    /// # Parameter
    ///
    /// * `transaksi` — transaksi yang sudah lolos validasi buku besar.
    /// * `sekarang` — stempel waktu Unix saat ini.
    ///
    /// Pemeriksaan saldo dan tanda tangan dilakukan pemanggil, karena memerlukan
    /// akses ke buku besar.
    pub fn tambah(&mut self, transaksi: Transaksi, sekarang: i64) -> Result<(), GalatBlockchain> {
        // 1. Deduplikasi berdasarkan hash.
        if self.cari(&transaksi.hash).is_some() {
            return Err(GalatBlockchain::TransaksiSudahAda {
                hash_transaksi: transaksi.hash,
            });
        }

        // 2. Biaya minimum. Transaksi penerbitan (hadiah penambang dan faucet)
        //    dibuat oleh node sendiri dan tidak membayar biaya.
        if !transaksi.jenis.adalah_penerbitan() && transaksi.biaya_transaksi < self.biaya_minimum {
            return Err(GalatBlockchain::BiayaTerlaluRendah {
                biaya: transaksi.biaya_transaksi,
                minimum: self.biaya_minimum,
            });
        }

        // 3. Tolak nonce yang sudah terpakai oleh transaksi lain di antrean
        //    (penggantian transaksi belum didukung).
        //
        //    Transaksi penerbitan tidak punya pengirim maupun nonce yang berarti,
        //    sehingga tidak boleh ikut diperiksa: tanpa pengecualian ini, dua
        //    klaim faucet untuk alamat berbeda akan saling menolak karena sama-sama
        //    memakai pengirim kosong dan nonce 0.
        if !transaksi.jenis.adalah_penerbitan()
            && self.entri.iter().any(|e| {
                !e.transaksi.jenis.adalah_penerbitan()
                    && e.transaksi.pengirim == transaksi.pengirim
                    && e.transaksi.nonce == transaksi.nonce
            })
        {
            return Err(GalatBlockchain::NonceTidakBerurutan {
                pengirim: transaksi.pengirim,
                nonce: transaksi.nonce,
            });
        }

        // 4. Kapasitas: usir entri berbiaya terendah bila transaksi baru lebih
        //    menguntungkan penambang.
        if self.entri.len() >= self.kapasitas {
            let indeks_termurah = self
                .entri
                .iter()
                .enumerate()
                .min_by_key(|(_, e)| e.transaksi.biaya_transaksi)
                .map(|(i, _)| i);

            match indeks_termurah {
                Some(i) if self.entri[i].transaksi.biaya_transaksi < transaksi.biaya_transaksi => {
                    self.entri.remove(i);
                }
                _ => {
                    return Err(GalatBlockchain::MempoolPenuh {
                        kapasitas: self.kapasitas,
                    })
                }
            }
        }

        self.entri.push(EntriMempool {
            transaksi,
            waktu_masuk: sekarang,
        });

        Ok(())
    }

    /// Memilih transaksi untuk dimasukkan ke blok berikutnya.
    ///
    /// Strategi: urutkan kandidat berdasarkan biaya tertinggi, lalu ambil
    /// transaksi yang nonce-nya tepat berurutan untuk setiap pengirim. Dengan
    /// begitu transaksi berbiaya tinggi tidak tertahan oleh transaksi berbiaya
    /// rendah dari pengirim yang sama.
    ///
    /// Parameter `nonce_awal` memetakan alamat pengirim ke nonce terakhir yang
    /// sudah terkonfirmasi di buku besar.
    pub fn pilih_untuk_blok(
        &self,
        batas: usize,
        nonce_awal: &HashMap<String, u64>,
    ) -> Vec<Transaksi> {
        let mut kandidat: Vec<&EntriMempool> = self.entri.iter().collect();
        kandidat.sort_by(|a, b| {
            b.transaksi
                .biaya_transaksi
                .cmp(&a.transaksi.biaya_transaksi)
                .then_with(|| a.transaksi.nonce.cmp(&b.transaksi.nonce))
        });

        let mut nonce_berjalan: HashMap<&str, u64> = HashMap::new();
        let mut terpilih: Vec<Transaksi> = Vec::new();
        let mut sudah_dipilih = vec![false; kandidat.len()];

        // Beberapa putaran diperlukan: transaksi berbiaya tinggi dengan nonce 2
        // baru bisa dipilih setelah nonce 1 masuk, meski urutan biayanya lebih
        // rendah. Putaran berhenti ketika tidak ada kemajuan lagi.
        loop {
            let mut ada_kemajuan = false;

            for (i, entri) in kandidat.iter().enumerate() {
                if sudah_dipilih[i] || terpilih.len() >= batas {
                    continue;
                }

                let transaksi = &entri.transaksi;

                // Transaksi penerbitan (faucet) tidak memiliki pengirim maupun
                // urutan nonce, sehingga selalu layak dimasukkan. Tanpa cabang
                // ini, faucet akan tertahan di antrean selamanya karena nonce 0
                // tidak pernah sama dengan `dasar + 1`.
                if transaksi.jenis.adalah_penerbitan() {
                    sudah_dipilih[i] = true;
                    terpilih.push(transaksi.clone());
                    ada_kemajuan = true;
                    continue;
                }

                let pengirim = transaksi.pengirim.as_str();
                let dasar = nonce_berjalan
                    .get(pengirim)
                    .copied()
                    .or_else(|| nonce_awal.get(pengirim).copied())
                    .unwrap_or(0);

                if transaksi.nonce == dasar + 1 {
                    sudah_dipilih[i] = true;
                    nonce_berjalan.insert(pengirim, transaksi.nonce);
                    terpilih.push(transaksi.clone());
                    ada_kemajuan = true;
                }
            }

            if !ada_kemajuan || terpilih.len() >= batas {
                break;
            }
        }

        terpilih
    }

    /// Menghapus transaksi yang sudah masuk blok.
    pub fn hapus(&mut self, daftar_hash: &[String]) {
        self.entri
            .retain(|e| !daftar_hash.iter().any(|h| h == &e.transaksi.hash));
    }

    /// Membuang entri yang melewati batas umur.
    ///
    /// Mengembalikan jumlah entri yang dibuang.
    pub fn bersihkan_kedaluwarsa(&mut self, sekarang: i64) -> usize {
        let batas = sekarang - self.umur_maksimum_detik;
        let sebelum = self.entri.len();
        self.entri.retain(|e| e.waktu_masuk >= batas);
        sebelum - self.entri.len()
    }

    /// Total biaya seluruh transaksi pada antrean.
    pub fn total_biaya(&self) -> u64 {
        self.entri.iter().fold(0u64, |akumulasi, e| {
            akumulasi.saturating_add(e.transaksi.biaya_transaksi)
        })
    }
}

#[cfg(test)]
mod uji_mempool {
    use super::*;
    use crate::dompet::Dompet;
    use crate::transaksi::JenisTransaksi;

    fn transfer_bertanda_tangan(dompet: &Dompet, nonce: u64, biaya: u64) -> Transaksi {
        let mut transaksi =
            Transaksi::buat_transfer(dompet.alamat_hex(), "b".repeat(64), 1_000, biaya, nonce);
        dompet.tanda_tangani(&mut transaksi).expect("tanda tangan");
        transaksi
    }

    #[test]
    fn tambah_dan_hitung_antrean() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();

        let tx1 = transfer_bertanda_tangan(&dompet, 1, 20_000);
        let tx2 = transfer_bertanda_tangan(&dompet, 2, 20_000);

        assert!(mempool.tambah(tx1, 1_000).is_ok());
        assert!(mempool.tambah(tx2, 1_000).is_ok());
        assert_eq!(mempool.jumlah(), 2);
    }

    #[test]
    fn duplikasi_ditolak() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();
        let tx = transfer_bertanda_tangan(&dompet, 1, 20_000);

        assert!(mempool.tambah(tx.clone(), 1_000).is_ok());
        assert!(matches!(
            mempool.tambah(tx, 1_000),
            Err(GalatBlockchain::TransaksiSudahAda { .. })
        ));
    }

    #[test]
    fn biaya_di_bawah_minimum_ditolak() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();
        let tx = transfer_bertanda_tangan(&dompet, 1, 1);

        assert!(matches!(
            mempool.tambah(tx, 1_000),
            Err(GalatBlockchain::BiayaTerlaluRendah { .. })
        ));
    }

    #[test]
    fn nonce_ganda_dari_pengirim_sama_ditolak() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();

        let tx1 = transfer_bertanda_tangan(&dompet, 1, 20_000);
        // Transaksi berbeda (jumlah biaya berbeda) tetapi nonce sama.
        let mut tx2 = Transaksi::buat_transfer(dompet.alamat_hex(), "c".repeat(64), 5, 30_000, 1);
        dompet.tanda_tangani(&mut tx2).expect("tanda tangan");

        assert!(mempool.tambah(tx1, 1_000).is_ok());
        assert!(matches!(
            mempool.tambah(tx2, 1_000),
            Err(GalatBlockchain::NonceTidakBerurutan { .. })
        ));
    }

    #[test]
    fn beberapa_klaim_faucet_tidak_saling_menolak() {
        let mut mempool = Mempool::baru();

        let tx1 = Transaksi::buat_faucet(&"a".repeat(64), 1_000, 1_000);
        let tx2 = Transaksi::buat_faucet(&"b".repeat(64), 1_000, 1_001);

        // Kedua transaksi penerbitan memakai pengirim kosong dan nonce 0, tetapi
        // keduanya harus tetap diterima karena penerbitan tidak punya nonce.
        mempool.tambah(tx1, 1_000).expect("faucet pertama masuk");
        mempool.tambah(tx2, 1_000).expect("faucet kedua masuk");
        assert_eq!(mempool.jumlah(), 2);
    }

    #[test]
    fn kapasitas_mengusir_biaya_terendah() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::dengan_kebijakan(2, 1_000, 3_600);

        let murah = transfer_bertanda_tangan(&dompet, 1, 5_000);
        let sedang = transfer_bertanda_tangan(&dompet, 2, 10_000);
        let mahal = transfer_bertanda_tangan(&dompet, 3, 50_000);

        mempool.tambah(murah.clone(), 1_000).expect("masuk");
        mempool.tambah(sedang, 1_000).expect("masuk");
        mempool
            .tambah(mahal.clone(), 1_000)
            .expect("mengusir yang termurah");

        assert_eq!(mempool.jumlah(), 2);
        assert!(mempool.cari(&murah.hash).is_none());
        assert!(mempool.cari(&mahal.hash).is_some());
    }

    #[test]
    fn kapasitas_menolak_biaya_lebih_rendah() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::dengan_kebijakan(1, 1_000, 3_600);

        let mahal = transfer_bertanda_tangan(&dompet, 1, 50_000);
        let murah = transfer_bertanda_tangan(&dompet, 2, 2_000);

        mempool.tambah(mahal.clone(), 1_000).expect("masuk");
        assert!(matches!(
            mempool.tambah(murah, 1_000),
            Err(GalatBlockchain::MempoolPenuh { .. })
        ));
    }

    #[test]
    fn pemilihan_blok_menghormati_urutan_nonce() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();

        // Nonce 2 dimasukkan lebih dulu dengan biaya lebih tinggi.
        let tx2 = transfer_bertanda_tangan(&dompet, 2, 90_000);
        let tx1 = transfer_bertanda_tangan(&dompet, 1, 20_000);

        mempool.tambah(tx2, 1_000).expect("masuk");
        mempool.tambah(tx1, 1_000).expect("masuk");

        let terpilih = mempool.pilih_untuk_blok(10, &HashMap::new());
        assert_eq!(terpilih.len(), 2);
        assert_eq!(terpilih[0].nonce, 1, "nonce 1 harus dipilih lebih dulu");
        assert_eq!(terpilih[1].nonce, 2);
    }

    #[test]
    fn pemilihan_blok_menyertakan_transaksi_faucet() {
        let mut mempool = Mempool::baru();
        mempool
            .tambah(Transaksi::buat_faucet(&"a".repeat(64), 1_000, 1_000), 1_000)
            .expect("masuk");

        // Faucet tidak punya nonce, jadi ia harus tetap terpilih meskipun
        // peta nonce awal kosong.
        let terpilih = mempool.pilih_untuk_blok(10, &HashMap::new());
        assert_eq!(terpilih.len(), 1);
        assert_eq!(terpilih[0].jenis, JenisTransaksi::Faucet);
    }

    #[test]
    fn pemilihan_blok_menghormati_batas() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();

        for nonce in 1..=5 {
            mempool
                .tambah(transfer_bertanda_tangan(&dompet, nonce, 20_000), 1_000)
                .expect("masuk");
        }

        let terpilih = mempool.pilih_untuk_blok(3, &HashMap::new());
        assert_eq!(terpilih.len(), 3);
    }

    #[test]
    fn kedaluwarsa_membuang_entri_lama() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::dengan_kebijakan(10, 1_000, 100);

        let tx = transfer_bertanda_tangan(&dompet, 1, 20_000);
        mempool.tambah(tx, 1_000).expect("masuk");

        assert_eq!(mempool.bersihkan_kedaluwarsa(1_050), 0);
        assert_eq!(mempool.bersihkan_kedaluwarsa(1_200), 1);
        assert!(mempool.kosong());
    }

    #[test]
    fn nonce_berikut_memperhitungkan_antrean() {
        let dompet = Dompet::buat_baru();
        let mut mempool = Mempool::baru();

        mempool
            .tambah(transfer_bertanda_tangan(&dompet, 1, 20_000), 1_000)
            .expect("masuk");

        assert_eq!(mempool.nonce_berikut(&dompet.alamat_hex(), 0), 2);
        assert_eq!(mempool.nonce_berikut(&dompet.alamat_hex(), 5), 6);
    }
}
