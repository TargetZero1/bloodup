use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use bloodup_archive::{ExtractOptions, extract_toolchain, reap_tombstones, remove_or_tombstone};
use bloodup_core::checksum::to_lower_hex;
use bloodup_core::{BloodPaths, BloodVersion, ChecksumList, Target};
use bloodup_net::{NetClient, parse_anomaly_manifest, parse_github_latest_tag};
use bloodup_shim::{
    PathUpdateResult, ensure_dir_in_user_path, resolve_active_toolchain, smoke_test_blood,
    sync_shims,
};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub struct InstallArgs {
    pub version: String,
    pub no_default: bool,
    pub archive: Option<PathBuf>,
    pub checksums: Option<PathBuf>,
    pub offline: bool,
    pub skip_smoke: bool,
    pub no_modify_path: bool,
    pub refresh_skill: bool,
}

#[derive(Serialize)]
struct ListEntry {
    version: String,
    active: bool,
    path: String,
}

pub fn install(args: InstallArgs) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let target = Target::detect_host().map_err(|e| e.to_string())?;
    let dest_root = &paths.toolchains_dir;
    fs::create_dir_all(dest_root).map_err(|e| e.to_string())?;
    let _ = reap_tombstones(dest_root);
    let previous_latest = paths.list_installed().into_iter().last();

    if let Some(archive_path) = args.archive {
        let version = BloodVersion::parse_str(&args.version).map_err(|e| e.to_string())?;
        let actual_sha = hash_file_sha256(&archive_path)?;
        if let Some(sums_path) = args.checksums {
            let text = fs::read_to_string(&sums_path).map_err(|e| e.to_string())?;
            let list = ChecksumList::parse(&text).map_err(|e| e.to_string())?;
            let name = archive_path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("invalid archive filename")?;
            list.verify_bytes(name, &actual_sha)
                .map_err(|e| e.to_string())?;
        }
        return finish_install(
            &paths,
            version,
            previous_latest,
            &archive_path,
            "local-archive",
            &actual_sha,
            target.is_windows(),
            args.no_default,
            args.skip_smoke,
            args.no_modify_path,
            args.refresh_skill,
        );
    }

    if args.offline {
        return Err("--offline requires --archive <PATH>".into());
    }

    let net = NetClient::new(env!("CARGO_PKG_VERSION"));
    let (version, url, expected_sha, source_repo) =
        resolve_remote_blood(&net, &args.version, target)?;
    fs::create_dir_all(&paths.tmp_dir).map_err(|e| e.to_string())?;
    let archive_name = target
        .blood_archive_name(version)
        .map_err(|e| e.to_string())?;
    let tmp_archive = paths.tmp_dir.join(&archive_name);

    println!("downloading Blood {version} ({target})...");
    let actual_sha = net
        .download_verified(&url, &tmp_archive, Some(&expected_sha))
        .map_err(|e| e.to_string())?;

    let result = finish_install(
        &paths,
        version,
        previous_latest,
        &tmp_archive,
        &source_repo,
        &actual_sha,
        target.is_windows(),
        args.no_default,
        args.skip_smoke,
        args.no_modify_path,
        args.refresh_skill,
    );
    let _ = fs::remove_file(&tmp_archive);
    result
}

#[allow(clippy::too_many_arguments)]
fn finish_install(
    paths: &BloodPaths,
    version: BloodVersion,
    previous_latest: Option<BloodVersion>,
    archive_path: &Path,
    source_repo: &str,
    sha256: &str,
    is_windows: bool,
    no_default: bool,
    skip_smoke: bool,
    no_modify_path: bool,
    refresh_skill: bool,
) -> Result<ExitCode, String> {
    let dest_dir = paths.toolchain_dir(version);
    println!("extracting Blood {version} to {}...", dest_dir.display());
    let report = extract_toolchain(
        archive_path,
        &dest_dir,
        &ExtractOptions {
            source_repo: source_repo.to_string(),
            archive_sha256: sha256.to_string(),
            expect_sysroot: true,
            is_windows_layout: is_windows,
        },
    )
    .map_err(|e| e.to_string())?;

    if !skip_smoke {
        let bin = paths.toolchain_blood_bin(version);
        let out = smoke_test_blood(&bin, version)?;
        println!("verified: {out}");
    }

    if !no_default {
        let mut settings = paths.load_settings();
        settings.default_toolchain = Some(version);
        paths.save_settings(&settings).map_err(|e| e.to_string())?;
    }

    if !no_modify_path {
        if let Ok(self_exe) = std::env::current_exe() {
            let _ = sync_shims(paths, &self_exe);
        }
        match ensure_dir_in_user_path(&paths.bin_dir) {
            Ok(PathUpdateResult::Added) => {
                println!(
                    "added {} to user PATH (open a new terminal to use it)",
                    paths.bin_dir.display()
                );
            }
            Ok(PathUpdateResult::ManualHint(hint)) => {
                println!("add to your shell profile: {hint}");
            }
            Ok(PathUpdateResult::AlreadyPresent) | Err(_) => {}
        }
    }

    if report.proof_mtimes_restored > 0 {
        println!(
            "installed Blood {version} ({} files, {} proof mtimes restored)",
            report.files_extracted, report.proof_mtimes_restored
        );
    } else {
        println!(
            "installed Blood {version} ({} files)",
            report.files_extracted
        );
    }

    if previous_latest.is_some_and(|prev| prev < version) {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        crate::upgrade_notes::print_upgrade_notes(paths, version, &cwd);
    }
    if refresh_skill {
        match crate::upgrade_notes::sync_skill_md(paths, version, None) {
            Ok(dst) => println!("synced SKILL.md to {}", dst.display()),
            Err(e) => eprintln!("warning: could not refresh SKILL.md: {e}"),
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn resolve_remote_blood(
    net: &NetClient,
    version_spec: &str,
    target: Target,
) -> Result<(BloodVersion, String, String, String), String> {
    if version_spec.eq_ignore_ascii_case("latest") {
        let manifest_url = format!(
            "{}/release/blood/cli/stable.json",
            net.release_base().trim_end_matches('/')
        );
        if let Ok(text) = net.get_text(&manifest_url, 1024 * 1024)
            && let Ok(manifest) = parse_anomaly_manifest(&text)
        {
            let version = manifest.parsed_version().map_err(|e| e.to_string())?;
            let (url, sha) = manifest
                .resolve_target(net.release_base(), target)
                .map_err(|e| e.to_string())?;
            return Ok((version, url, sha, "anomalyco/blood".into()));
        }
        let api_url = bloodup_net::github::github_latest_api_url("anomalyco/blood");
        let text = net
            .get_text(&api_url, 1024 * 1024)
            .map_err(|e| e.to_string())?;
        let version = parse_github_latest_tag(&text).map_err(|e| e.to_string())?;
        return resolve_github_version(net, version, target);
    }
    let version = BloodVersion::parse_str(version_spec).map_err(|e| e.to_string())?;
    resolve_github_version(net, version, target)
}

fn resolve_github_version(
    net: &NetClient,
    version: BloodVersion,
    target: Target,
) -> Result<(BloodVersion, String, String, String), String> {
    let asset = target
        .blood_archive_name(version)
        .map_err(|e| e.to_string())?;
    let url = bloodup_net::github_asset_url("anomalyco/blood", version, target)
        .map_err(|e| e.to_string())?;
    let sums_url = bloodup_net::github_checksums_url("anomalyco/blood", version, "SHA256SUMS.txt");
    let sums_text = net.get_checksums(&sums_url).map_err(|e| e.to_string())?;
    let sums = ChecksumList::parse(&sums_text).map_err(|e| e.to_string())?;
    let sha = sums.lookup(&asset).map_err(|e| e.to_string())?.to_string();
    Ok((version, url, sha, "anomalyco/blood".into()))
}

pub fn set_default(version_spec: &str) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let version = BloodVersion::parse_str(version_spec).map_err(|e| e.to_string())?;
    if !paths.toolchain_blood_bin(version).is_file() {
        return Err(format!(
            "Blood {version} is not installed. Run `bloodup install {version}`."
        ));
    }
    let mut settings = paths.load_settings();
    settings.default_toolchain = Some(version);
    paths.save_settings(&settings).map_err(|e| e.to_string())?;
    println!("default Blood toolchain set to {version}");
    Ok(ExitCode::SUCCESS)
}

pub fn list(json: bool) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let active = resolve_active_toolchain(&paths, &cwd).map(|r| r.version);
    let installed = paths.list_installed();
    if json {
        let rows: Vec<ListEntry> = installed
            .into_iter()
            .map(|v| ListEntry {
                version: v.to_string(),
                active: active == Some(v),
                path: paths.toolchain_dir(v).display().to_string(),
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
        );
        return Ok(ExitCode::SUCCESS);
    }
    if installed.is_empty() {
        println!("no Blood toolchains installed");
        return Ok(ExitCode::SUCCESS);
    }
    for v in installed {
        let marker = if active == Some(v) { "*" } else { " " };
        println!("{marker} {v}  {}", paths.toolchain_dir(v).display());
    }
    Ok(ExitCode::SUCCESS)
}

pub fn uninstall(version_spec: &str) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let version = BloodVersion::parse_str(version_spec).map_err(|e| e.to_string())?;
    let dir = paths.toolchain_dir(version);
    if !dir.exists() {
        return Err(format!("Blood {version} is not installed"));
    }
    if remove_or_tombstone(&dir).map_err(|e| e.to_string())? {
        println!("scheduled locked files in Blood {version} for cleanup on next run");
    }
    let _ = reap_tombstones(&paths.toolchains_dir);
    let mut settings = paths.load_settings();
    if settings.default_toolchain == Some(version) {
        settings.default_toolchain = paths.list_installed().into_iter().last();
        paths.save_settings(&settings).map_err(|e| e.to_string())?;
    }
    println!("uninstalled Blood {version}");
    Ok(ExitCode::SUCCESS)
}

pub fn which(json: bool) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(res) = resolve_active_toolchain(&paths, &cwd) else {
        return Err("no active Blood toolchain found".into());
    };
    let bin = paths.toolchain_blood_bin(res.version);
    if json {
        let val = serde_json::json!({
            "version": res.version.to_string(),
            "source": format!("{:?}", res.source),
            "binary": bin.display().to_string(),
            "installed": bin.is_file(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?
        );
    } else {
        println!("{} ({:?}) -> {}", res.version, res.source, bin.display());
    }
    Ok(ExitCode::SUCCESS)
}

pub fn run_version(version_spec: &str, args: &[String]) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let version = BloodVersion::parse_str(version_spec).map_err(|e| e.to_string())?;
    let bin = paths.toolchain_blood_bin(version);
    if !bin.is_file() {
        return Err(format!("Blood {version} is not installed"));
    }
    let status = Command::new(&bin)
        .args(args)
        .env("BLOOD_TOOLCHAIN_ACTIVE", "1")
        .status()
        .map_err(|e| e.to_string())?;
    Ok(ExitCode::from(
        status.code().unwrap_or(1).clamp(0, 255) as u8
    ))
}

pub fn update(check_only: bool, json: bool) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let target = Target::detect_host().map_err(|e| e.to_string())?;
    let net = NetClient::new(env!("CARGO_PKG_VERSION"));
    let (latest, _, _, _) = resolve_remote_blood(&net, "latest", target)?;
    let installed_latest = paths.list_installed().into_iter().last();
    let up_to_date = installed_latest.is_some_and(|v| v >= latest);

    if check_only || up_to_date {
        if json {
            let val = serde_json::json!({
                "latest": latest.to_string(),
                "installed": installed_latest.map(|v| v.to_string()),
                "up_to_date": up_to_date,
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?
            );
        } else if up_to_date {
            println!("Blood is up to date ({})", installed_latest.unwrap());
        } else {
            println!("Blood update available: {latest}");
        }
        return Ok(if up_to_date {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        });
    }

    install(InstallArgs {
        version: latest.to_string(),
        no_default: false,
        archive: None,
        checksums: None,
        offline: false,
        skip_smoke: false,
        no_modify_path: false,
        refresh_skill: false,
    })
}

fn hash_file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(to_lower_hex(&hasher.finalize()))
}
