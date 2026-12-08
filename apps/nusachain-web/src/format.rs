//! Pemformatan angka, waktu, dan hash dengan kaidah Indonesia.
//!
//! Semua nilai token pada protokol disimpan sebagai bilangan bulat dalam satuan
//! terkecil. Modul ini yang bertanggung jawab mengubahnya menjadi teks yang
//! enak dibaca tanpa pernah memakai bilangan pecahan untuk perhitungan.

use js_sys::Date;
use wasm_bindgen::JsValue;

use nusachain_core::konstanta::UNIT_PER_NUSA;

/// Nama bulan singkat dalam bahasa Indonesia.
const BULAN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

/// Menambahkan pemisah ribuan titik pada bilangan bulat.
pub fn angka(nilai: u64) -> String {
    let teks = nilai.to_string();
    let panjang = teks.len();
    let mut hasil = String::with_capacity(panjang + panjang / 3);

    for (posisi, karakter) in teks.chars().enumerate() {
        if posisi > 0 && (panjang - posisi) % 3 == 0 {
            hasil.push('.');
        }
        hasil.push(karakter);
    }

    hasil
}

/// Memotong nol di belakang koma pada bagian pecahan.
fn rapikan_pecahan(pecahan: &str) -> &str {
    let tanpa_nol = pecahan.trim_end_matches('0');
    if tanpa_nol.is_empty() {
        "0"
    } else {
        tanpa_nol
    }
}

/// Memformat nilai dalam satuan terkecil menjadi `NUSA`.
///
/// Contoh: `150_000_000` menjadi `1,5 NUSA`. Nol di belakang koma selalu
/// dipangkas sehingga nilai bulat tampil bersih.
pub fn nusa(satuan: u64) -> String {
    let utuh = satuan / UNIT_PER_NUSA;
    let sisa = satuan % UNIT_PER_NUSA;

    if sisa == 0 {
        return format!("{} NUSA", angka(utuh));
    }

    let pecahan = format!("{sisa:08}");
    format!("{},{} NUSA", angka(utuh), rapikan_pecahan(&pecahan))
}

/// Memformat nilai tanpa satuan, untuk kolom tabel yang sudah berjudul.
pub fn nusa_tanpa_satuan(satuan: u64) -> String {
    let teks = nusa(satuan);
    teks.trim_end_matches(" NUSA").to_string()
}

/// Memformat nilai desimal dengan koma sebagai pemisah desimal.
pub fn desimal(nilai: f64, digit: usize) -> String {
    if !nilai.is_finite() {
        return "—".to_string();
    }

    let teks = format!("{nilai:.digit$}");
    let (utuh, pecahan) = match teks.split_once('.') {
        Some((utuh, pecahan)) => (utuh, Some(pecahan)),
        None => (teks.as_str(), None),
    };

    let utuh_bertanda = match utuh.strip_prefix('-') {
        Some(sisa) => format!("-{}", angka(sisa.parse::<u64>().unwrap_or(0))),
        None => angka(utuh.parse::<u64>().unwrap_or(0)),
    };

    match pecahan {
        Some(pecahan) => format!("{utuh_bertanda},{}", rapikan_pecahan(pecahan)),
        None => utuh_bertanda,
    }
}

/// Memformat ukuran berkas.
pub fn ukuran_byte(byte: u64) -> String {
    const SATUAN: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut nilai = byte as f64;
    let mut indeks = 0;

    while nilai >= 1024.0 && indeks < SATUAN.len() - 1 {
        nilai /= 1024.0;
        indeks += 1;
    }

    if indeks == 0 {
        format!("{} {}", angka(byte), SATUAN[indeks])
    } else {
        format!("{} {}", desimal(nilai, 1), SATUAN[indeks])
    }
}

/// Memformat durasi dalam detik menjadi teks yang mudah dibaca.
pub fn durasi(detik: i64) -> String {
    if detik <= 0 {
        return "0 detik".to_string();
    }

    let hari = detik / 86_400;
    let jam = (detik % 86_400) / 3_600;
    let menit = (detik % 3_600) / 60;
    let sisa = detik % 60;

    let mut bagian: Vec<String> = Vec::new();
    if hari > 0 {
        bagian.push(format!("{hari} hari"));
    }
    if jam > 0 {
        bagian.push(format!("{jam} jam"));
    }
    if menit > 0 && hari == 0 {
        bagian.push(format!("{menit} menit"));
    }
    if sisa > 0 && hari == 0 && jam == 0 {
        bagian.push(format!("{sisa} detik"));
    }

    if bagian.is_empty() {
        "kurang dari sedetik".to_string()
    } else {
        bagian.join(" ")
    }
}

/// Membungkus stempel waktu Unix menjadi objek `Date` peramban.
fn ke_tanggal(unix: i64) -> Date {
    Date::new(&JsValue::from_f64(unix as f64 * 1000.0))
}

/// Tanggal lokal dalam format `12 Mar 2025`.
pub fn tanggal(unix: i64) -> String {
    if unix <= 0 {
        return "—".to_string();
    }
    let tanggal_obj = ke_tanggal(unix);
    let bulan = BULAN[(tanggal_obj.get_month() as usize).min(11)];
    format!(
        "{} {} {}",
        tanggal_obj.get_date(),
        bulan,
        tanggal_obj.get_full_year()
    )
}

/// Tanggal dan jam lokal dalam format `12 Mar 2025, 14.03`.
pub fn waktu(unix: i64) -> String {
    if unix <= 0 {
        return "—".to_string();
    }
    let tanggal_obj = ke_tanggal(unix);
    format!(
        "{}, {:02}.{:02}",
        tanggal(unix),
        tanggal_obj.get_hours(),
        tanggal_obj.get_minutes()
    )
}

/// Jam lokal presisi detik dalam format `14.03.27`.
pub fn jam_presisi(unix: i64) -> String {
    if unix <= 0 {
        return "—".to_string();
    }
    let tanggal_obj = ke_tanggal(unix);
    format!(
        "{:02}.{:02}.{:02}",
        tanggal_obj.get_hours(),
        tanggal_obj.get_minutes(),
        tanggal_obj.get_seconds()
    )
}

/// Jam lokal tanpa menit, dipakai sebagai label sumbu grafik (`14.00`).
pub fn jam_singkat(unix: i64) -> String {
    if unix <= 0 {
        return "—".to_string();
    }
    format!("{:02}.00", ke_tanggal(unix).get_hours())
}

/// Waktu relatif terhadap sekarang, misalnya `3 menit lalu`.
pub fn relatif(unix: i64) -> String {
    if unix <= 0 {
        return "—".to_string();
    }

    let sekarang = (Date::now() / 1000.0) as i64;
    let selisih = sekarang - unix;

    if selisih < 0 {
        return "baru saja".to_string();
    }

    match selisih {
        0..=4 => "baru saja".to_string(),
        5..=59 => format!("{selisih} detik lalu"),
        60..=3_599 => format!("{} menit lalu", selisih / 60),
        3_600..=86_399 => format!("{} jam lalu", selisih / 3_600),
        86_400..=2_591_999 => format!("{} hari lalu", selisih / 86_400),
        _ => tanggal(unix),
    }
}

/// Memotong hash panjang di tengah agar muat pada tabel.
pub fn hash_pendek(hash: &str) -> String {
    const AWAL: usize = 10;
    const AKHIR: usize = 6;

    if hash.chars().count() <= AWAL + AKHIR + 1 {
        return hash.to_string();
    }

    let depan: String = hash.chars().take(AWAL).collect();
    let belakang: String = hash.chars().skip(hash.chars().count() - AKHIR).collect();
    format!("{depan}…{belakang}")
}

/// Memotong alamat menjadi bentuk ringkas `abcd1234…ef5678`.
pub fn alamat_pendek(alamat: &str) -> String {
    const AWAL: usize = 8;
    const AKHIR: usize = 6;

    if alamat.is_empty() {
        return "—".to_string();
    }

    if alamat.chars().count() <= AWAL + AKHIR + 1 {
        return alamat.to_string();
    }

    let depan: String = alamat.chars().take(AWAL).collect();
    let belakang: String = alamat
        .chars()
        .skip(alamat.chars().count() - AKHIR)
        .collect();
    format!("{depan}…{belakang}")
}

/// Laju hash per detik dalam notasi ringkas.
pub fn laju_hash(per_detik: f64) -> String {
    if per_detik <= 0.0 || !per_detik.is_finite() {
        return "—".to_string();
    }

    if per_detik >= 1_000_000.0 {
        format!("{} MH/s", desimal(per_detik / 1_000_000.0, 2))
    } else if per_detik >= 1_000.0 {
        format!("{} kH/s", desimal(per_detik / 1_000.0, 1))
    } else {
        format!("{} H/s", desimal(per_detik, 0))
    }
}

/// Membaca masukan pengguna menjadi nilai NUSA dalam satuan terkecil.
///
/// Menerima koma maupun titik sebagai pemisah desimal. Mengembalikan `None`
/// bila masukan tidak sah atau melebihi presisi yang didukung protokol.
pub fn urai_nusa(masukan: &str) -> Option<u64> {
    let bersih = masukan.trim().replace('.', "").replace(',', ".");
    let bersih = if bersih.is_empty() { "0" } else { &bersih };

    let (utuh, pecahan) = match bersih.split_once('.') {
        Some((utuh, pecahan)) => (utuh, pecahan),
        None => (bersih, ""),
    };

    if pecahan.len() > 8 {
        return None;
    }

    let utuh: u64 = if utuh.is_empty() {
        0
    } else {
        utuh.parse().ok()?
    };

    let mut pecahan_penuh = pecahan.to_string();
    while pecahan_penuh.len() < 8 {
        pecahan_penuh.push('0');
    }
    let pecahan: u64 = if pecahan_penuh.is_empty() {
        0
    } else {
        pecahan_penuh.parse().ok()?
    };

    gabung_satuan(utuh, pecahan)
}

/// Menggabungkan bagian utuh dan pecahan menjadi satuan terkecil.
fn gabung_satuan(utuh: u64, pecahan: u64) -> Option<u64> {
    utuh.checked_mul(UNIT_PER_NUSA)?.checked_add(pecahan)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn pemisah_ribuan_memakai_titik() {
        assert_eq!(angka(0), "0");
        assert_eq!(angka(999), "999");
        assert_eq!(angka(1_000), "1.000");
        assert_eq!(angka(1_234_567), "1.234.567");
    }

    #[test]
    fn nilai_bulat_tampil_tanpa_pecahan() {
        assert_eq!(nusa(50 * UNIT_PER_NUSA), "50 NUSA");
        assert_eq!(nusa(0), "0 NUSA");
    }

    #[test]
    fn nilai_pecahan_dipangkas_nol_belakang() {
        assert_eq!(nusa(UNIT_PER_NUSA / 2), "0,5 NUSA");
        assert_eq!(nusa(UNIT_PER_NUSA + UNIT_PER_NUSA / 4), "1,25 NUSA");
    }

    #[test]
    fn masukan_pengguna_memakai_konvensi_indonesia() {
        // Koma adalah pemisah desimal, titik adalah pemisah ribuan.
        assert_eq!(urai_nusa("1,5"), Some(UNIT_PER_NUSA + UNIT_PER_NUSA / 2));
        assert_eq!(urai_nusa("1.500"), Some(1_500 * UNIT_PER_NUSA));
        assert_eq!(urai_nusa("10"), Some(10 * UNIT_PER_NUSA));
        assert_eq!(urai_nusa("0,00000001"), Some(1));
        assert_eq!(urai_nusa("0,000000001"), None);
        assert_eq!(urai_nusa("bukan angka"), None);
    }

    #[test]
    fn hash_pendek_menjaga_awalan_dan_akhiran() {
        let hash = "000c5e5b7a1f4d3c2b1a09f8e7d6c5b4a3928170615243342516170819a0b1c2";
        let pendek = hash_pendek(hash);
        assert!(pendek.starts_with("000c5e5b7a"));
        assert!(pendek.ends_with("a0b1c2"));
        assert!(pendek.contains('…'));
    }

    #[test]
    fn durasi_memilih_satuan_terbesar() {
        assert_eq!(durasi(0), "0 detik");
        assert_eq!(durasi(45), "45 detik");
        assert_eq!(durasi(125), "2 menit 5 detik");
        assert_eq!(durasi(120), "2 menit");
        assert_eq!(durasi(3_900), "1 jam 5 menit");
        assert_eq!(durasi(90_000), "1 hari 1 jam");
    }

    #[test]
    fn ukuran_byte_memakai_satuan_tepat() {
        assert_eq!(ukuran_byte(512), "512 B");
        assert_eq!(ukuran_byte(1_589_248), "1,5 MB");
    }
}
