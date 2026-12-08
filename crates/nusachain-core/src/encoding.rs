//! Format serialisasi biner kanonikal (versioned) untuk hashing konsensus.
//!
//! # Mengapa bukan JSON
//!
//! Hash blok dan transaksi adalah komitmen kriptografis. Bila input hash berasal
//! dari JSON, hasilnya bergantung pada urutan kunci, spasi, dan cara pustaka
//! melakukan *pretty print* — semuanya di luar kendali protokol. Dua node yang
//! secara logis memiliki blok identik bisa menghasilkan hash berbeda.
//!
//! Karena itu NusaChain memakai encoding biner eksplisit dengan aturan berikut:
//!
//! 1. Semua bilangan bulat memakai *little-endian*.
//! 2. String panjang variabel selalu diawali panjang `u32` (little-endian)
//!    dalam satuan byte, lalu byte UTF-8-nya.
//! 3. Setiap struktur diawali *magic* 4 byte dan nomor versi 1 byte.
//! 4. Tidak ada padding, tidak ada field opsional implisit, tidak ada urutan
//!    yang bergantung pada `HashMap`.
//!
//! Konsekuensinya encoding ini **deterministik dan bebas ambiguitas**: tidak ada
//! dua struktur berbeda yang dapat menghasilkan byte yang sama.
//!
//! # Tata letak header blok (versi 1)
//!
//! ```text
//! magic           4 byte   "NUSB"
//! versi           1 byte   = 1
//! indeks          u64
//! waktu_dibuat    i64
//! hash_sebelumnya  u32 + utf8
//! akar_transaksi   u32 + utf8
//! tingkat_kesulitan u32
//! nonce           u64
//! ```
//!
//! Blok lengkap = header di atas, lalu `u32` jumlah transaksi, lalu encoding
//! setiap transaksi secara berurutan. **Hash blok hanya dihitung dari header**,
//! karena header sudah mengikat seluruh transaksi melalui `akar_transaksi`.

use crate::blok::Blok;
use crate::galat::GalatBlockchain;
use crate::transaksi::{JenisTransaksi, Transaksi};

/// Versi format encoding yang berlaku saat ini.
pub const VERSI_ENCODING: u8 = 1;

/// Magic untuk header blok.
pub const MAGIC_BLOK: [u8; 4] = *b"NUSB";
/// Magic untuk transaksi.
pub const MAGIC_TRANSAKSI: [u8; 4] = *b"NUST";

/// Penulis biner dengan API berantai (*builder*).
#[derive(Debug, Default)]
pub struct Penulis {
    buf: Vec<u8>,
}

impl Penulis {
    /// Membuat penulis baru dengan kapasitas awal yang wajar untuk header blok.
    pub fn baru() -> Self {
        Self {
            buf: Vec::with_capacity(256),
        }
    }

    /// Menulis magic 4 byte.
    pub fn magic(&mut self, magic: [u8; 4]) -> &mut Self {
        self.buf.extend_from_slice(&magic);
        self
    }

    /// Menulis satu byte.
    pub fn u8(&mut self, nilai: u8) -> &mut Self {
        self.buf.push(nilai);
        self
    }

    /// Menulis `u32` little-endian.
    pub fn u32(&mut self, nilai: u32) -> &mut Self {
        self.buf.extend_from_slice(&nilai.to_le_bytes());
        self
    }

    /// Menulis `u64` little-endian.
    pub fn u64(&mut self, nilai: u64) -> &mut Self {
        self.buf.extend_from_slice(&nilai.to_le_bytes());
        self
    }

    /// Menulis `i64` little-endian.
    pub fn i64(&mut self, nilai: i64) -> &mut Self {
        self.buf.extend_from_slice(&nilai.to_le_bytes());
        self
    }

    /// Menulis string dengan awalan panjang `u32`.
    pub fn string(&mut self, nilai: &str) -> &mut Self {
        let bytes = nilai.as_bytes();
        self.u32(bytes.len() as u32);
        self.buf.extend_from_slice(bytes);
        self
    }

    /// Menutup penulis dan mengambil buffer hasilnya.
    pub fn selesai(self) -> Vec<u8> {
        self.buf
    }
}

/// Pembaca biner yang aman terhadap data rusak.
pub struct Pembaca<'a> {
    data: &'a [u8],
    posisi: usize,
}

impl<'a> Pembaca<'a> {
    /// Membuat pembaca atas potongan byte tertentu.
    pub fn baru(data: &'a [u8]) -> Self {
        Self { data, posisi: 0 }
    }

    fn ambil(&mut self, jumlah: usize) -> Result<&'a [u8], GalatBlockchain> {
        let akhir =
            self.posisi
                .checked_add(jumlah)
                .ok_or_else(|| GalatBlockchain::EncodingTidakValid {
                    pesan: "panjang data meluap".to_string(),
                })?;

        if akhir > self.data.len() {
            return Err(GalatBlockchain::EncodingTidakValid {
                pesan: format!(
                    "data terpotong: butuh {jumlah} byte pada offset {}, tersisa {} byte",
                    self.posisi,
                    self.data.len().saturating_sub(self.posisi)
                ),
            });
        }

        let potongan = &self.data[self.posisi..akhir];
        self.posisi = akhir;
        Ok(potongan)
    }

    /// Membaca magic 4 byte dan memastikan nilainya sesuai.
    pub fn magic(&mut self, diharapkan: [u8; 4]) -> Result<(), GalatBlockchain> {
        let byte = self.ambil(4)?;
        if byte != diharapkan {
            return Err(GalatBlockchain::EncodingTidakValid {
                pesan: "magic tidak dikenali".to_string(),
            });
        }
        Ok(())
    }

    /// Membaca nomor versi dan menolak versi yang tidak dikenal.
    pub fn versi(&mut self) -> Result<u8, GalatBlockchain> {
        let versi = self.u8()?;
        if versi != VERSI_ENCODING {
            return Err(GalatBlockchain::EncodingTidakValid {
                pesan: format!("versi encoding {versi} tidak didukung"),
            });
        }
        Ok(versi)
    }

    /// Membaca satu byte.
    pub fn u8(&mut self) -> Result<u8, GalatBlockchain> {
        Ok(self.ambil(1)?[0])
    }

    /// Membaca `u32` little-endian.
    pub fn u32(&mut self) -> Result<u32, GalatBlockchain> {
        let byte = self.ambil(4)?;
        let mut arr = [0u8; 4];
        arr.copy_from_slice(byte);
        Ok(u32::from_le_bytes(arr))
    }

    /// Membaca `u64` little-endian.
    pub fn u64(&mut self) -> Result<u64, GalatBlockchain> {
        let byte = self.ambil(8)?;
        let mut arr = [0u8; 8];
        arr.copy_from_slice(byte);
        Ok(u64::from_le_bytes(arr))
    }

    /// Membaca `i64` little-endian.
    pub fn i64(&mut self) -> Result<i64, GalatBlockchain> {
        let byte = self.ambil(8)?;
        let mut arr = [0u8; 8];
        arr.copy_from_slice(byte);
        Ok(i64::from_le_bytes(arr))
    }

    /// Membaca string dengan awalan panjang `u32`.
    pub fn string(&mut self) -> Result<String, GalatBlockchain> {
        let panjang = self.u32()? as usize;
        let byte = self.ambil(panjang)?;
        String::from_utf8(byte.to_vec()).map_err(|_| GalatBlockchain::EncodingTidakValid {
            pesan: "string bukan UTF-8 valid".to_string(),
        })
    }

    /// Memastikan seluruh byte sudah terbaca.
    pub fn pastikan_habis(&self) -> Result<(), GalatBlockchain> {
        if self.posisi != self.data.len() {
            return Err(GalatBlockchain::EncodingTidakValid {
                pesan: format!(
                    "tersisa {} byte yang tidak terbaca",
                    self.data.len() - self.posisi
                ),
            });
        }
        Ok(())
    }
}

/// Meng-encode bagian header blok (input hash konsensus).
pub fn encode_header_blok(blok: &Blok) -> Vec<u8> {
    let mut penulis = Penulis::baru();
    penulis
        .magic(MAGIC_BLOK)
        .u8(VERSI_ENCODING)
        .u64(blok.indeks)
        .i64(blok.waktu_dibuat)
        .string(&blok.hash_sebelumnya)
        .string(&blok.akar_transaksi)
        .u32(blok.tingkat_kesulitan)
        .u64(blok.nonce);
    penulis.selesai()
}

/// Menulis bagian transaksi yang menjadi *preimage* hash.
///
/// Bagian ini sengaja **tidak** memuat tanda tangan. Alasannya: tanda tangan
/// dibubuhkan atas hash transaksi, sehingga bila tanda tangan ikut masuk ke
/// preimage hash, proses penandatanganan menjadi melingkar (hash berubah setelah
/// ditandatangani, lalu tanda tangan menjadi tidak sah).
fn tulis_badan_transaksi(transaksi: &Transaksi) -> Vec<u8> {
    let mut penulis = Penulis::baru();
    penulis
        .magic(MAGIC_TRANSAKSI)
        .u8(VERSI_ENCODING)
        .u8(transaksi.jenis.kode())
        .string(&transaksi.pengirim)
        .string(&transaksi.penerima)
        .u64(transaksi.jumlah)
        .u64(transaksi.biaya_transaksi)
        .u64(transaksi.nonce);
    penulis.selesai()
}

/// Meng-encode *preimage* hash transaksi (tanpa tanda tangan).
///
/// Inilah satu-satunya input yang sah untuk [`crate::transaksi::Transaksi::hitung_ulang_hash`]
/// dan untuk proses penandatanganan Ed25519.
pub fn encode_transaksi_untuk_hash(transaksi: &Transaksi) -> Vec<u8> {
    tulis_badan_transaksi(transaksi)
}

/// Meng-encode transaksi secara lengkap, termasuk tanda tangan.
///
/// Dipakai untuk penyimpanan dan transportasi, bukan untuk hashing.
pub fn encode_transaksi(transaksi: &Transaksi) -> Vec<u8> {
    let mut hasil = tulis_badan_transaksi(transaksi);

    match &transaksi.tanda_tangan {
        Some(tanda_tangan) => {
            let mut penulis = Penulis::baru();
            penulis.u8(1).string(tanda_tangan);
            hasil.extend_from_slice(&penulis.selesai());
        }
        None => hasil.push(0),
    }

    hasil
}

/// Meng-encode blok lengkap (header + seluruh transaksi).
///
/// Dipakai sebagai format penyimpanan dan transportasi. Hash blok **tidak**
/// dihitung dari encoding ini, melainkan dari [`encode_header_blok`].
pub fn encode_blok(blok: &Blok) -> Vec<u8> {
    let mut hasil = encode_header_blok(blok);
    let mut penulis = Penulis::baru();
    penulis.u32(blok.daftar_transaksi.len() as u32);
    hasil.extend_from_slice(&penulis.selesai());

    for transaksi in &blok.daftar_transaksi {
        hasil.extend_from_slice(&encode_transaksi(transaksi));
    }

    hasil
}

/// Mendekode transaksi dari format biner kanonikal.
pub fn decode_transaksi(data: &[u8]) -> Result<Transaksi, GalatBlockchain> {
    let mut pembaca = Pembaca::baru(data);
    pembaca.magic(MAGIC_TRANSAKSI)?;
    pembaca.versi()?;

    let jenis = JenisTransaksi::dari_kode(pembaca.u8()?).ok_or_else(|| {
        GalatBlockchain::EncodingTidakValid {
            pesan: "jenis transaksi tidak dikenali".to_string(),
        }
    })?;

    let pengirim = pembaca.string()?;
    let penerima = pembaca.string()?;
    let jumlah = pembaca.u64()?;
    let biaya_transaksi = pembaca.u64()?;
    let nonce = pembaca.u64()?;

    let tanda_tangan = match pembaca.u8()? {
        0 => None,
        1 => Some(pembaca.string()?),
        lain => {
            return Err(GalatBlockchain::EncodingTidakValid {
                pesan: format!("penanda tanda tangan {lain} tidak dikenali"),
            })
        }
    };

    pembaca.pastikan_habis()?;

    let mut transaksi = Transaksi {
        jenis,
        pengirim,
        penerima,
        jumlah,
        biaya_transaksi,
        nonce,
        tanda_tangan,
        hash: String::new(),
    };
    transaksi.hash = transaksi.hitung_ulang_hash();
    Ok(transaksi)
}

/// Mendekode blok lengkap dari format biner kanonikal.
pub fn decode_blok(data: &[u8]) -> Result<Blok, GalatBlockchain> {
    let mut pembaca = Pembaca::baru(data);
    pembaca.magic(MAGIC_BLOK)?;
    pembaca.versi()?;

    let indeks = pembaca.u64()?;
    let waktu_dibuat = pembaca.i64()?;
    let hash_sebelumnya = pembaca.string()?;
    let akar_transaksi = pembaca.string()?;
    let tingkat_kesulitan = pembaca.u32()?;
    let nonce = pembaca.u64()?;

    let jumlah_transaksi = pembaca.u32()? as usize;
    let sisa = &data[pembaca.posisi()..];
    let mut daftar_transaksi = Vec::with_capacity(jumlah_transaksi.min(1024));
    let mut offset = 0usize;

    for _ in 0..jumlah_transaksi {
        let transaksi = baca_transaksi_berantai(sisa, offset)?;
        offset += transaksi.0;
        daftar_transaksi.push(transaksi.1);
    }

    let mut blok = Blok {
        indeks,
        waktu_dibuat,
        hash_sebelumnya,
        akar_transaksi,
        tingkat_kesulitan,
        nonce,
        hash: String::new(),
        daftar_transaksi,
    };
    blok.hash = blok.hitung_ulang_hash();
    Ok(blok)
}

/// Membaca satu transaksi dari buffer gabungan dan mengembalikan
/// (jumlah byte terpakai, transaksi).
fn baca_transaksi_berantai(
    data: &[u8],
    offset: usize,
) -> Result<(usize, Transaksi), GalatBlockchain> {
    let sisa = &data[offset..];
    let mut pembaca = Pembaca::baru(sisa);
    pembaca.magic(MAGIC_TRANSAKSI)?;
    pembaca.versi()?;

    let jenis = JenisTransaksi::dari_kode(pembaca.u8()?).ok_or_else(|| {
        GalatBlockchain::EncodingTidakValid {
            pesan: "jenis transaksi tidak dikenali".to_string(),
        }
    })?;

    let pengirim = pembaca.string()?;
    let penerima = pembaca.string()?;
    let jumlah = pembaca.u64()?;
    let biaya_transaksi = pembaca.u64()?;
    let nonce = pembaca.u64()?;

    let tanda_tangan = match pembaca.u8()? {
        0 => None,
        1 => Some(pembaca.string()?),
        lain => {
            return Err(GalatBlockchain::EncodingTidakValid {
                pesan: format!("penanda tanda tangan {lain} tidak dikenali"),
            })
        }
    };

    let terpakai = pembaca.posisi();
    let mut transaksi = Transaksi {
        jenis,
        pengirim,
        penerima,
        jumlah,
        biaya_transaksi,
        nonce,
        tanda_tangan,
        hash: String::new(),
    };
    transaksi.hash = transaksi.hitung_ulang_hash();
    Ok((terpakai, transaksi))
}

impl Pembaca<'_> {
    /// Posisi baca saat ini di dalam buffer.
    pub fn posisi(&self) -> usize {
        self.posisi
    }
}

#[cfg(test)]
mod uji_encoding {
    use super::*;

    #[test]
    fn transaksi_round_trip() {
        let asli = Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 1_000, 25, 7);
        let biner = encode_transaksi(&asli);
        let hasil = decode_transaksi(&biner).expect("harus dapat didekode");
        assert_eq!(hasil, asli);
        assert_eq!(hasil.hash, asli.hash);
    }

    #[test]
    fn blok_round_trip() {
        let transaksi = vec![
            Transaksi::buat_hadiah(3, &"c".repeat(64), 5_000),
            Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 10, 1, 1),
        ];
        let blok = Blok::buat_blok_baru(3, "d".repeat(64), transaksi, 4, 12_345, 1_700_000_100);
        let biner = encode_blok(&blok);
        let hasil = decode_blok(&biner).expect("harus dapat didekode");
        assert_eq!(hasil, blok);
        assert_eq!(hasil.hash, blok.hash);
    }

    #[test]
    fn hash_header_tidak_berubah_oleh_urutan_penulisan() {
        let blok = Blok::buat_blok_baru(1, "0".repeat(64), vec![], 3, 9, 1_700_000_000);
        let a = encode_header_blok(&blok);
        let b = encode_header_blok(&blok);
        assert_eq!(a, b, "encoding harus deterministik");
    }

    #[test]
    fn data_terpotong_ditolak() {
        let transaksi = Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 1, 1, 1);
        let biner = encode_transaksi(&transaksi);
        let terpotong = &biner[..biner.len() - 3];
        assert!(decode_transaksi(terpotong).is_err());
    }

    #[test]
    fn magic_salah_ditolak() {
        let transaksi = Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 1, 1, 1);
        let mut biner = encode_transaksi(&transaksi);
        biner[0] = b'X';
        assert!(decode_transaksi(&biner).is_err());
    }

    #[test]
    fn versi_tidak_dikenal_ditolak() {
        let transaksi = Transaksi::buat_transfer("a".repeat(64), "b".repeat(64), 1, 1, 1);
        let mut biner = encode_transaksi(&transaksi);
        biner[4] = 99;
        assert!(decode_transaksi(&biner).is_err());
    }
}
