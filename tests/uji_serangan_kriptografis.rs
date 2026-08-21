use nusa_chain::dompet::Dompet;
use nusa_chain::konsensus::MesinKonsensus;
use nusa_chain::rantai::RantaiBlok;
use nusa_chain::status::StatusBukuBesar;
use nusa_chain::transaksi::Transaksi;

#[test]
fn uji_serangan_manipulasi_isi_blok() {
    let mut rantai = RantaiBlok::baru();

    // Tambang blok sah #1
    let blok_1 = MesinKonsensus::tambang_blok(
        1,
        rantai.blok_terakhir().hash.clone(),
        vec![],
        rantai.tingkat_kesulitan,
        1700000010,
    );
    assert!(rantai.tambah_blok(blok_1).is_ok());

    // Tambang blok sah #2
    let blok_2 = MesinKonsensus::tambang_blok(
        2,
        rantai.blok_terakhir().hash.clone(),
        vec![],
        rantai.tingkat_kesulitan,
        1700000020,
    );
    assert!(rantai.tambah_blok(blok_2).is_ok());
    assert!(rantai.validasi_integritas().is_ok());

    // SERANGAN: Penyerang mencoba mengubah data blok #1
    rantai.daftar_blok[1].akar_transaksi = "manipulasi_hacker_merkle_root".to_string();

    // Verifikasi: Rantai harus mendeteksi manipulasi dan menolak integritas
    let hasil_validasi = rantai.validasi_integritas();
    assert!(hasil_validasi.is_err(), "Rantai wajib mendeteksi manipulasi data blok!");
}

#[test]
fn uji_serangan_pemalsuan_tanda_tangan() {
    let dompet_korban = Dompet::buat_baru();
    let dompet_penyerang = Dompet::buat_baru();

    let mut status = StatusBukuBesar::baru();

    // Beri saldo 1000 ke korban
    let cb = Transaksi::buat_transaksi_coinbase(&dompet_korban.alamat_hex, 1000);
    assert!(status.terapkan_transaksi(&cb).is_ok());

    // Penyerang membuat transaksi seolah-olah dari korban ke penyerang
    let mut tx_palsu = Transaksi::buat_transaksi_baru(
        dompet_korban.alamat_hex.clone(),
        dompet_penyerang.alamat_hex.clone(),
        500,
        1,
        1,
    );

    // Penyerang menandatangani dengan kunci miliknya sendiri
    assert!(dompet_penyerang.tanda_tangani_transaksi(&mut tx_palsu).is_ok());

    // State machine harus menolak transaksi palsu ini
    let hasil = status.terapkan_transaksi(&tx_palsu);
    assert!(hasil.is_err(), "Transaksi dengan tanda tangan palsu wajib ditolak!");
}

#[test]
fn uji_serangan_pengulangan_replay_attack() {
    let dompet_alice = Dompet::buat_baru();
    let dompet_bob = Dompet::buat_baru();
    let mut status = StatusBukuBesar::baru();

    // Beri saldo 1000 ke Alice
    let cb = Transaksi::buat_transaksi_coinbase(&dompet_alice.alamat_hex, 1000);
    assert!(status.terapkan_transaksi(&cb).is_ok());

    // Alice kirim 100 ke Bob (Nonce 1)
    let mut tx = Transaksi::buat_transaksi_baru(
        dompet_alice.alamat_hex.clone(),
        dompet_bob.alamat_hex.clone(),
        100,
        1,
        1,
    );
    assert!(dompet_alice.tanda_tangani_transaksi(&mut tx).is_ok());

    // Eksekusi pertama: Berhasil
    assert!(status.terapkan_transaksi(&tx).is_ok());
    assert_eq!(status.ambil_saldo(&dompet_alice.alamat_hex), 899);

    // SERANGAN REPLAY: Penyerang mencoba menyiarkan ulang transaksi yang sama (Nonce tetap 1)
    let hasil_replay = status.terapkan_transaksi(&tx);
    assert!(hasil_replay.is_err(), "Replay attack dengan nonce usang wajib ditolak!");
    assert_eq!(status.ambil_saldo(&dompet_alice.alamat_hex), 899, "Saldo tidak boleh berkurang lagi!");
}

#[test]
fn uji_serangan_pengeluaran_ganda_double_spending() {
    let dompet_alice = Dompet::buat_baru();
    let dompet_bob = Dompet::buat_baru();
    let dompet_charlie = Dompet::buat_baru();
    let mut status = StatusBukuBesar::baru();

    // Alice punya saldo 100
    let cb = Transaksi::buat_transaksi_coinbase(&dompet_alice.alamat_hex, 100);
    assert!(status.terapkan_transaksi(&cb).is_ok());

    // Tx 1: Alice kirim 80 ke Bob
    let mut tx1 = Transaksi::buat_transaksi_baru(
        dompet_alice.alamat_hex.clone(),
        dompet_bob.alamat_hex.clone(),
        80,
        1,
        1,
    );
    assert!(dompet_alice.tanda_tangani_transaksi(&mut tx1).is_ok());

    // Tx 2: Alice kirim 80 ke Charlie dengan nonce 2 (Padahal saldo sisa tinggal 19)
    let mut tx2 = Transaksi::buat_transaksi_baru(
        dompet_alice.alamat_hex.clone(),
        dompet_charlie.alamat_hex.clone(),
        80,
        1,
        2,
    );
    assert!(dompet_alice.tanda_tangani_transaksi(&mut tx2).is_ok());

    // Eksekusi Tx 1 berhasil
    assert!(status.terapkan_transaksi(&tx1).is_ok());

    // Eksekusi Tx 2 harus gagal karena saldo tidak mencukupi (Double Spend dicegah)
    let hasil_tx2 = status.terapkan_transaksi(&tx2);
    assert!(hasil_tx2.is_err(), "Double spending wajib digagalkan karena saldo tidak cukup!");
}
