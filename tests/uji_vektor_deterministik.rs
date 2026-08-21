use nusa_chain::blok::Blok;
use nusa_chain::dompet::{verifikasi_tanda_tangan_transaksi, Dompet};
use nusa_chain::status::StatusBukuBesar;
use nusa_chain::transaksi::Transaksi;
use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct VektorGenesis {
    indeks: u64,
    waktu_dibuat: i64,
    hash_sebelumnya: String,
    akar_transaksi: String,
    tingkat_kesulitan: u32,
    nonce: u64,
    string_kanonikal: String,
}

#[derive(Deserialize)]
struct AkunUji {
    kunci_privat_hex: String,
    alamat_hex: String,
}

#[derive(Deserialize)]
struct DaftarAkunUji {
    alice: AkunUji,
    bob: AkunUji,
}

#[derive(Deserialize)]
struct KasusUjiTx {
    pengirim: String,
    penerima: String,
    jumlah: u64,
    biaya_transaksi: u64,
    nonce: u64,
    data_kanonikal: Option<String>,
    harus_valid: bool,
    #[allow(dead_code)]
    alasan_gagal: Option<String>,
}

#[derive(Deserialize)]
struct BerkasVektorUji {
    blok_genesis: VektorGenesis,
    akun_uji: DaftarAkunUji,
    kasus_uji_transaksi: Vec<KasusUjiTx>,
}

#[test]
fn uji_vektor_blok_genesis_deterministik() {
    let konten = fs::read_to_string("tests/fixtures/test_vectors.json")
        .expect("Gagal membaca berkas test_vectors.json");
    let data: BerkasVektorUji = serde_json::from_str(&konten).expect("JSON tidak valid");

    let blok_genesis = Blok::buat_blok_genesis();

    assert_eq!(blok_genesis.indeks, data.blok_genesis.indeks);
    assert_eq!(blok_genesis.waktu_dibuat, data.blok_genesis.waktu_dibuat);
    assert_eq!(blok_genesis.hash_sebelumnya, data.blok_genesis.hash_sebelumnya);
    assert_eq!(blok_genesis.akar_transaksi, data.blok_genesis.akar_transaksi);
    assert_eq!(blok_genesis.tingkat_kesulitan, data.blok_genesis.tingkat_kesulitan);
    assert_eq!(blok_genesis.nonce, data.blok_genesis.nonce);
    assert_eq!(blok_genesis.string_kanonikal(), data.blok_genesis.string_kanonikal);
}

#[test]
fn uji_vektor_dompet_dan_tanda_tangan() {
    let konten = fs::read_to_string("tests/fixtures/test_vectors.json")
        .expect("Gagal membaca berkas test_vectors.json");
    let data: BerkasVektorUji = serde_json::from_str(&konten).expect("JSON tidak valid");

    let dompet_alice = Dompet::dari_kunci_privat_hex(&data.akun_uji.alice.kunci_privat_hex)
        .expect("Kunci privat Alice harus valid");
    assert_eq!(dompet_alice.alamat_hex, data.akun_uji.alice.alamat_hex);

    let dompet_bob = Dompet::dari_kunci_privat_hex(&data.akun_uji.bob.kunci_privat_hex)
        .expect("Kunci privat Bob harus valid");
    assert_eq!(dompet_bob.alamat_hex, data.akun_uji.bob.alamat_hex);

    let mut tx = Transaksi::buat_transaksi_baru(
        dompet_alice.alamat_hex.clone(),
        dompet_bob.alamat_hex.clone(),
        50,
        1,
        1,
    );

    assert_eq!(
        tx.string_kanonikal(),
        data.kasus_uji_transaksi[0]
            .data_kanonikal
            .as_ref()
            .unwrap()
            .as_str()
    );

    dompet_alice
        .tanda_tangani_transaksi(&mut tx)
        .expect("Harus berhasil menandatangani transaksi");

    let valid = verifikasi_tanda_tangan_transaksi(&tx).expect("Verifikasi tanda tangan gagal");
    assert!(valid);
}

#[test]
fn uji_vektor_transisi_status_dan_saldo() {
    let konten = fs::read_to_string("tests/fixtures/test_vectors.json")
        .expect("Gagal membaca berkas test_vectors.json");
    let data: BerkasVektorUji = serde_json::from_str(&konten).expect("JSON tidak valid");

    let mut status = StatusBukuBesar::baru();
    let dompet_alice = Dompet::dari_kunci_privat_hex(&data.akun_uji.alice.kunci_privat_hex).unwrap();

    // 1. Berikan saldo awal 100 via Coinbase
    let cb = Transaksi::buat_transaksi_coinbase(&dompet_alice.alamat_hex, 100);
    assert!(status.terapkan_transaksi(&cb).is_ok());

    // 2. Transaksi valid (50 + 1 biaya)
    let kasus_valid = &data.kasus_uji_transaksi[0];
    assert!(kasus_valid.harus_valid);
    let mut tx_valid = Transaksi::buat_transaksi_baru(
        kasus_valid.pengirim.clone(),
        kasus_valid.penerima.clone(),
        kasus_valid.jumlah,
        kasus_valid.biaya_transaksi,
        kasus_valid.nonce,
    );
    dompet_alice.tanda_tangani_transaksi(&mut tx_valid).unwrap();
    assert!(status.terapkan_transaksi(&tx_valid).is_ok());
    assert_eq!(status.ambil_saldo(&dompet_alice.alamat_hex), 49); // 100 - 51

    // 3. Kasus saldo tidak cukup
    let kasus_kurang = &data.kasus_uji_transaksi[1];
    let mut tx_kurang = Transaksi::buat_transaksi_baru(
        kasus_kurang.pengirim.clone(),
        kasus_kurang.penerima.clone(),
        kasus_kurang.jumlah,
        kasus_kurang.biaya_transaksi,
        2, // Nonce 2
    );
    dompet_alice.tanda_tangani_transaksi(&mut tx_kurang).unwrap();
    assert!(status.terapkan_transaksi(&tx_kurang).is_err());
}
