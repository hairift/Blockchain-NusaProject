//! Primitif kriptografi NusaChain.
//!
//! Modul ini sengaja hanya membungkus algoritma yang sudah mapan (SHA-256 dari
//! crate `sha2`) dan tidak pernah mengimplementasikan algoritma kriptografi
//! sendiri. Konstruksi Merkle di bawah ini mengikuti konvensi pemisahan domain
//! (domain separation) untuk mencegah serangan *second preimage*: daun diberi
//! prefiks `0x00` dan simpul internal diberi prefiks `0x01`.

use sha2::{Digest, Sha256};

/// Prefiks untuk simpul daun Merkle.
const PREFIKS_DAUN: u8 = 0x00;
/// Prefiks untuk simpul internal Merkle.
const PREFIKS_SIMPUL: u8 = 0x01;

/// Menghitung digest SHA-256 mentah dari potongan byte.
pub fn digest_sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let keluaran = hasher.finalize();
    let mut hasil = [0u8; 32];
    hasil.copy_from_slice(&keluaran);
    hasil
}

/// Menghitung sidik jari SHA-256 sebagai string heksadesimal 64 karakter.
pub fn hitung_hash_sha256(data: &[u8]) -> String {
    hex::encode(digest_sha256(data))
}

/// Mengubah string hash heksadesimal menjadi 32 byte.
///
/// String yang bukan heksadesimal valid atau panjangnya bukan 32 byte akan
/// di-hash ulang sebagai byte UTF-8 mentah. Perilaku ini deterministik dan
/// tidak melemahkan validasi: akar Merkle yang tersimpan pada blok tetap harus
/// cocok dengan hasil perhitungan ulang.
fn byte_daun(hash_hex: &str) -> [u8; 32] {
    match hex::decode(hash_hex) {
        Ok(bytes) if bytes.len() == 32 => {
            let mut hasil = [0u8; 32];
            hasil.copy_from_slice(&bytes);
            hasil
        }
        _ => digest_sha256(hash_hex.as_bytes()),
    }
}

/// Membungkus satu daun dengan prefiks domain.
fn simpul_daun(hash_hex: &str) -> [u8; 32] {
    let isi = byte_daun(hash_hex);
    let mut bahan = Vec::with_capacity(33);
    bahan.push(PREFIKS_DAUN);
    bahan.extend_from_slice(&isi);
    digest_sha256(&bahan)
}

/// Menggabungkan dua simpul anak menjadi simpul induk.
fn simpul_induk(kiri: &[u8; 32], kanan: &[u8; 32]) -> [u8; 32] {
    let mut bahan = Vec::with_capacity(65);
    bahan.push(PREFIKS_SIMPUL);
    bahan.extend_from_slice(kiri);
    bahan.extend_from_slice(kanan);
    digest_sha256(&bahan)
}

/// Menghitung akar Merkle dari daftar hash transaksi.
///
/// Bila daftar kosong, hasilnya adalah hash SHA-256 dari string kosong — nilai
/// yang sama dengan blok tanpa transaksi pada versi sebelumnya sehingga blok
/// genesis lama tetap dapat diverifikasi.
///
/// Bila jumlah daun ganjil pada suatu tingkat, daun terakhir diduplikasi
/// (konvensi yang sama dengan Bitcoin).
pub fn akar_merkle(daftar_hash: &[String]) -> String {
    if daftar_hash.is_empty() {
        return hitung_hash_sha256(b"");
    }

    let mut tingkat: Vec<[u8; 32]> = daftar_hash.iter().map(|h| simpul_daun(h)).collect();

    while tingkat.len() > 1 {
        let mut berikutnya = Vec::with_capacity(tingkat.len().div_ceil(2));
        let mut i = 0;
        while i < tingkat.len() {
            let kiri = tingkat[i];
            let kanan = if i + 1 < tingkat.len() {
                tingkat[i + 1]
            } else {
                // Duplikasi simpul terakhir saat jumlahnya ganjil.
                tingkat[i]
            };
            berikutnya.push(simpul_induk(&kiri, &kanan));
            i += 2;
        }
        tingkat = berikutnya;
    }

    hex::encode(tingkat[0])
}

/// Bukti inklusi Merkle untuk satu transaksi di dalam blok.
///
/// Dipakai explorer untuk membuktikan bahwa sebuah transaksi benar-benar bagian
/// dari blok tanpa perlu mengunduh seluruh daftar transaksi.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuktiMerkle {
    /// Hash transaksi yang dibuktikan.
    pub hash_transaksi: String,
    /// Posisi transaksi di dalam blok (berbasis nol).
    pub indeks: usize,
    /// Jumlah transaksi pada blok.
    pub total_daun: usize,
    /// Jalur dari daun menuju akar.
    pub jalur: Vec<LangkahMerkle>,
}

/// Satu langkah pada jalur bukti Merkle.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LangkahMerkle {
    /// `true` bila simpul pendamping berada di sisi kiri.
    pub pendamping_kiri: bool,
    /// Hash heksadesimal simpul pendamping.
    pub hash_pendamping: String,
}

/// Membuat bukti inklusi untuk transaksi pada posisi `indeks`.
///
/// Mengembalikan `None` bila indeks berada di luar jangkauan.
pub fn buat_bukti_merkle(daftar_hash: &[String], indeks: usize) -> Option<BuktiMerkle> {
    if indeks >= daftar_hash.len() {
        return None;
    }

    let total_daun = daftar_hash.len();
    let mut tingkat: Vec<[u8; 32]> = daftar_hash.iter().map(|h| simpul_daun(h)).collect();
    let mut posisi = indeks;
    let mut jalur = Vec::new();

    while tingkat.len() > 1 {
        let pendamping_kiri = posisi % 2 == 1;
        let posisi_pendamping = if pendamping_kiri {
            posisi - 1
        } else if posisi + 1 < tingkat.len() {
            posisi + 1
        } else {
            posisi
        };

        jalur.push(LangkahMerkle {
            pendamping_kiri,
            hash_pendamping: hex::encode(tingkat[posisi_pendamping]),
        });

        let mut berikutnya = Vec::with_capacity(tingkat.len().div_ceil(2));
        let mut i = 0;
        while i < tingkat.len() {
            let kiri = tingkat[i];
            let kanan = if i + 1 < tingkat.len() {
                tingkat[i + 1]
            } else {
                tingkat[i]
            };
            berikutnya.push(simpul_induk(&kiri, &kanan));
            i += 2;
        }
        tingkat = berikutnya;
        posisi /= 2;
    }

    Some(BuktiMerkle {
        hash_transaksi: daftar_hash[indeks].clone(),
        indeks,
        total_daun,
        jalur,
    })
}

/// Memverifikasi bukti inklusi terhadap akar Merkle yang diketahui.
pub fn verifikasi_bukti_merkle(akar: &str, bukti: &BuktiMerkle) -> bool {
    let mut berjalan = simpul_daun(&bukti.hash_transaksi);

    for langkah in &bukti.jalur {
        let pendamping = match hex::decode(&langkah.hash_pendamping) {
            Ok(bytes) if bytes.len() == 32 => {
                let mut hasil = [0u8; 32];
                hasil.copy_from_slice(&bytes);
                hasil
            }
            _ => return false,
        };

        berjalan = if langkah.pendamping_kiri {
            simpul_induk(&pendamping, &berjalan)
        } else {
            simpul_induk(&berjalan, &pendamping)
        };
    }

    hex::encode(berjalan) == akar
}

#[cfg(test)]
mod uji_kripto {
    use super::*;

    #[test]
    fn hash_sha256_vektor_terkenal() {
        assert_eq!(
            hitung_hash_sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn akar_merkle_kosong_stabil() {
        assert_eq!(akar_merkle(&[]), hitung_hash_sha256(b""));
    }

    #[test]
    fn akar_merkle_satu_daun() {
        let daun = vec![hitung_hash_sha256(b"nusa")];
        assert_eq!(akar_merkle(&daun), hex::encode(simpul_daun(&daun[0])));
    }

    #[test]
    fn akar_merkle_berubah_bila_daun_berubah() {
        let a = vec![hitung_hash_sha256(b"satu"), hitung_hash_sha256(b"dua")];
        let b = vec![hitung_hash_sha256(b"satu"), hitung_hash_sha256(b"tiga")];
        assert_ne!(akar_merkle(&a), akar_merkle(&b));
    }

    #[test]
    fn bukti_inklusi_valid_untuk_semua_posisi() {
        let daun: Vec<String> = (0..7)
            .map(|i| hitung_hash_sha256(format!("transaksi-{i}").as_bytes()))
            .collect();
        let akar = akar_merkle(&daun);

        for i in 0..daun.len() {
            let bukti = buat_bukti_merkle(&daun, i).expect("bukti harus terbentuk");
            assert!(
                verifikasi_bukti_merkle(&akar, &bukti),
                "bukti untuk indeks {i} seharusnya valid"
            );
        }
    }

    #[test]
    fn bukti_inklusi_menolak_akar_palsu() {
        let daun: Vec<String> = (0..4)
            .map(|i| hitung_hash_sha256(format!("tx-{i}").as_bytes()))
            .collect();
        let akar_palsu = hitung_hash_sha256(b"akar-palsu");
        let bukti = buat_bukti_merkle(&daun, 2).expect("bukti harus terbentuk");
        assert!(!verifikasi_bukti_merkle(&akar_palsu, &bukti));
    }

    #[test]
    fn bukti_merkle_di_luar_jangkauan_mengembalikan_none() {
        let daun = vec![hitung_hash_sha256(b"a")];
        assert!(buat_bukti_merkle(&daun, 5).is_none());
    }
}
