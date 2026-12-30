use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use bloodup_core::checksum::sha256_hex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_bloodup")
}

fn temp_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "bloodup-cli-{label}-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cli_help_tools_list_and_doctor_json() {
    let out = Command::new(bin_path()).arg("--help").output().unwrap();
    assert!(out.status.success());

    let tools = Command::new(bin_path())
        .args(["tools", "list", "--json"])
        .output()
        .unwrap();
    assert!(tools.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&tools.stdout).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 12);

    let doc = Command::new(bin_path())
        .args(["doctor", "--json"])
        .output()
        .unwrap();
    let doc_json: serde_json::Value = serde_json::from_slice(&doc.stdout).unwrap();
    assert!(
        doc_json
            .get("checks")
            .and_then(|c| c.as_array())
            .unwrap()
            .len()
            >= 6
    );
}

#[test]
fn cli_offline_install_list_default_which_cache_and_uninstall() {
    let work = temp_dir("lifecycle");
    let blood_home = work.join("blood-home");
    let cache_home = work.join("cache-home");
    let archive = work.join("blood-0.0.27-windows-x86_64.zip");
    let sums = work.join("SHA256SUMS.txt");

    {
        let file = File::create(&archive).unwrap();
        let mut zw = ZipWriter::new(file);
        let opt = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        if cfg!(windows) {
            zw.start_file("bin/blood.exe", opt).unwrap();
            zw.write_all(b"stub-bin").unwrap();
            zw.start_file("share/blood/std-store/sysroot.k2", opt)
                .unwrap();
            zw.write_all(b"stub-sysroot").unwrap();
        } else {
            zw.start_file("blood", opt).unwrap();
            zw.write_all(b"stub-bin").unwrap();
            zw.start_file("std-store/sysroot.k2", opt).unwrap();
            zw.write_all(b"stub-sysroot").unwrap();
        }
        zw.finish().unwrap();
    }
    let archive_bytes = fs::read(&archive).unwrap();
    let digest = sha256_hex(&archive_bytes);
    fs::write(
        &sums,
        format!("{digest}  blood-0.0.27-windows-x86_64.zip\n"),
    )
    .unwrap();

    let run = |args: &[&str]| {
        Command::new(bin_path())
            .args(args)
            .env("BLOOD_HOME", &blood_home)
            .env("BLOOD_CACHE_DIR", &cache_home)
            .output()
            .unwrap()
    };

    let inst = run(&[
        "install",
        "0.0.27",
        "--offline",
        "--skip-smoke",
        "--no-modify-path",
        "--archive",
        archive.to_str().unwrap(),
        "--checksums",
        sums.to_str().unwrap(),
    ]);
    assert!(
        inst.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&inst.stderr)
    );

    let list_out = run(&["list", "--json"]);
    assert!(list_out.status.success());
    let rows: serde_json::Value = serde_json::from_slice(&list_out.stdout).unwrap();
    assert_eq!(rows[0]["version"], "0.0.27");
    assert_eq!(rows[0]["active"], true);

    let which_out = run(&["which", "--json"]);
    assert!(which_out.status.success());

    let cache_out = run(&["cache", "status", "--json"]);
    assert!(cache_out.status.success());
    let cache_json: serde_json::Value = serde_json::from_slice(&cache_out.stdout).unwrap();
    assert!(
        cache_json["pkgs_path"]
            .as_str()
            .unwrap()
            .ends_with("v1\\pkgs")
            || cache_json["pkgs_path"]
                .as_str()
                .unwrap()
                .ends_with("v1/pkgs")
    );

    let uninst = run(&["uninstall", "0.0.27"]);
    assert!(uninst.status.success());

    let _ = fs::remove_dir_all(&work);
}
