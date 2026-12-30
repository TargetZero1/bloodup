use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bloodup_archive::{
    DOTNET_TO_UNIX_TICKS, ExtractOptions, PROOF_MTIMES_ENTRY, extract_toolchain,
};
use filetime::FileTime;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn temp_test_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "bloodup-arch-{label}-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn extracts_windows_zip_and_restores_exact_proof_mtimes() {
    let work = temp_test_dir("proofs");
    let zip_path = work.join("blood-0.0.27-windows-x86_64.zip");
    let dest = work.join("v0.0.27");

    let proof_a = "share/blood/std-store/k2-std/0a1b/proofs/alpha.k2p";
    let proof_b = "share/blood/std-store/k2-std/0a1b/proofs/beta.k2p";
    let t_a = DOTNET_TO_UNIX_TICKS + 1_798_588_801 * 10_000_000 + 2_345_670;
    let t_b = DOTNET_TO_UNIX_TICKS + 1_798_588_802 * 10_000_000 + 9_876_540;

    let mut sidecar = Vec::new();
    sidecar.extend_from_slice(&t_a.to_le_bytes());
    sidecar.extend_from_slice(&t_b.to_le_bytes());

    {
        let file = File::create(&zip_path).unwrap();
        let mut zw = ZipWriter::new(file);
        let opt = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("bin/blood.exe", opt).unwrap();
        zw.write_all(b"fake-blood-exe").unwrap();
        zw.start_file("share/blood/std-store/sysroot.k2", opt)
            .unwrap();
        zw.write_all(b"sysroot-data").unwrap();
        // Write proofs out of order to ensure ordinal sorting is applied.
        zw.start_file(proof_b, opt).unwrap();
        zw.write_all(b"b").unwrap();
        zw.start_file(proof_a, opt).unwrap();
        zw.write_all(b"a").unwrap();
        zw.start_file(PROOF_MTIMES_ENTRY, opt).unwrap();
        zw.write_all(&sidecar).unwrap();
        zw.finish().unwrap();
    }

    let report = extract_toolchain(
        &zip_path,
        &dest,
        &ExtractOptions {
            source_repo: "anomalyco/blood".into(),
            archive_sha256: "abc".into(),
            expect_sysroot: true,
            is_windows_layout: true,
        },
    )
    .unwrap();

    assert_eq!(report.proof_mtimes_restored, 2);
    assert!(!dest.join(PROOF_MTIMES_ENTRY).exists());
    assert!(dest.join(".source-repo").is_file());

    let meta_a = fs::metadata(dest.join(proof_a)).unwrap();
    let meta_b = fs::metadata(dest.join(proof_b)).unwrap();
    assert_eq!(
        FileTime::from_last_modification_time(&meta_a).unix_seconds(),
        1_798_588_801
    );
    assert_eq!(
        FileTime::from_last_modification_time(&meta_a).nanoseconds(),
        234_567_000
    );
    assert_eq!(
        FileTime::from_last_modification_time(&meta_b).unix_seconds(),
        1_798_588_802
    );
    assert_eq!(
        FileTime::from_last_modification_time(&meta_b).nanoseconds(),
        987_654_000
    );

    let _ = fs::remove_dir_all(&work);
}

#[test]
fn rejects_zip_slip_traversal() {
    let work = temp_test_dir("slip");
    let zip_path = work.join("evil.zip");
    let dest = work.join("out");

    {
        let file = File::create(&zip_path).unwrap();
        let mut zw = ZipWriter::new(file);
        let opt = SimpleFileOptions::default();
        zw.start_file("../escape.txt", opt).unwrap();
        zw.write_all(b"nope").unwrap();
        zw.finish().unwrap();
    }

    let err = extract_toolchain(
        &zip_path,
        &dest,
        &ExtractOptions {
            source_repo: "x".into(),
            archive_sha256: "y".into(),
            expect_sysroot: false,
            is_windows_layout: true,
        },
    );
    assert!(err.is_err());
    assert!(!work.join("escape.txt").exists());
    let _ = fs::remove_dir_all(&work);
}
