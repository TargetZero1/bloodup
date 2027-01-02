use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bloodup_archive::{ExtractOptions, extract_toolchain, reap_tombstones, remove_or_tombstone};
use bloodup_core::{BloodPaths, TOOL_CATALOG, Target, find_tool};
use bloodup_net::{NetClient, parse_anomaly_manifest, thorn_v2_sig_url, verify_thorn_v2_signature};
use bloodup_shim::{PathUpdateResult, ensure_dir_in_user_path};
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum ToolsCmd {
    /// List thorn and the 19 first-party Blood CLI tools
    List {
        #[arg(long)]
        json: bool,
    },
    /// Install one or more tools from the Blood CLI suite (`all` installs every tool)
    Install { names: Vec<String> },
    /// Update one or more installed tools (`all` updates every catalog tool)
    Update { names: Vec<String> },
}

pub fn run(cmd: ToolsCmd) -> Result<ExitCode, String> {
    match cmd {
        ToolsCmd::List { json } => list_tools(json),
        ToolsCmd::Install { names } | ToolsCmd::Update { names } => install_tools(&names),
    }
}

fn list_tools(json: bool) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let ext = if cfg!(windows) { ".exe" } else { "" };
    if json {
        let rows: Vec<_> = TOOL_CATALOG
            .iter()
            .map(|t| {
                serde_json::json!({
                    "name": t.name,
                    "repo": t.github_repo,
                    "summary": t.summary,
                    "installed": paths.tools_dir.join(t.name).join(format!("{}{ext}", t.name)).is_file()
                        || paths.bin_dir.join(format!("{}{ext}", t.name)).is_file(),
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
        );
        return Ok(ExitCode::SUCCESS);
    }
    for t in TOOL_CATALOG {
        println!("{:<12} {}", t.name, t.summary);
    }
    Ok(ExitCode::SUCCESS)
}

fn install_tools(names: &[String]) -> Result<ExitCode, String> {
    if names.is_empty() {
        return Err("specify at least one tool name (or `all`)".into());
    }
    let expanded: Vec<String> = if names.iter().any(|n| n == "all") {
        TOOL_CATALOG.iter().map(|t| t.name.to_string()).collect()
    } else {
        names.to_vec()
    };

    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let host = Target::detect_host().map_err(|e| e.to_string())?;
    let net = NetClient::new(env!("CARGO_PKG_VERSION"));
    fs::create_dir_all(&paths.tmp_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&paths.tools_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&paths.bin_dir).map_err(|e| e.to_string())?;
    let _ = reap_tombstones(&paths.tools_dir);
    let _ = reap_tombstones(&paths.bin_dir);

    for name in expanded {
        let spec = find_tool(&name)
            .ok_or_else(|| format!("unknown tool '{name}' (run `bloodup tools list`)"))?;
        let manifest_url = spec.anomaly_manifest_url(net.release_base());
        let text = net
            .get_text(&manifest_url, 1024 * 1024)
            .map_err(|e| e.to_string())?;
        let manifest = parse_anomaly_manifest(&text).map_err(|e| e.to_string())?;
        let version = manifest.parsed_version().map_err(|e| e.to_string())?;

        let target = if host == Target::LinuxX64 && spec.has_linux_baseline && !has_avx2() {
            Target::LinuxX64Baseline
        } else {
            host
        };
        let (url, sha) = manifest
            .resolve_target(net.release_base(), target)
            .map_err(|e| e.to_string())?;

        let ext = if url.ends_with(".zip") {
            "zip"
        } else if url.ends_with(".tar.gz") {
            "tar.gz"
        } else if cfg!(windows) {
            "exe"
        } else {
            "bin"
        };
        let tmp_file = paths.tmp_dir.join(format!("{}-{version}.{ext}", spec.name));
        println!("downloading {} {version} ({target})...", spec.name);
        let actual_sha = net
            .download_verified(&url, &tmp_file, Some(&sha))
            .map_err(|e| e.to_string())?;

        // Fail-closed Ed25519 signature verification for raw thorn artifacts.
        if spec.name == "thorn" && ext != "zip" && ext != "tar.gz" {
            let sig_url = thorn_v2_sig_url(&version.to_string(), target);
            let sig_bytes = net.get_bytes(&sig_url, 256).map_err(|e| e.to_string())?;
            if let Err(err) = verify_thorn_v2_signature(
                "stable",
                target,
                &version.to_string(),
                &actual_sha,
                &sig_bytes,
            ) {
                let _ = fs::remove_file(&tmp_file);
                return Err(err.to_string());
            }
            println!("verified Ed25519 signature for thorn {version}");
        }

        if ext == "zip" || ext == "tar.gz" {
            let dest = paths.tools_dir.join(spec.name);
            extract_toolchain(
                &tmp_file,
                &dest,
                &ExtractOptions {
                    source_repo: spec.github_repo.to_string(),
                    archive_sha256: actual_sha,
                    expect_sysroot: false,
                    is_windows_layout: target.is_windows(),
                },
            )
            .map_err(|e| e.to_string())?;
            let src_bin =
                find_extracted_tool_binary(&dest, spec.name, cfg!(windows)).ok_or_else(|| {
                    format!(
                        "extracted {} archive did not contain expected binary '{}'",
                        spec.name,
                        tool_exe_name(spec.name, cfg!(windows))
                    )
                })?;
            expose_tool_binary(&src_bin, &paths.bin_dir, spec.name, cfg!(windows))?;
        } else {
            let dest_bin = paths.bin_dir.join(tool_exe_name(spec.name, cfg!(windows)));
            if dest_bin.symlink_metadata().is_ok() {
                let _ = remove_or_tombstone(&dest_bin);
            }
            fs::rename(&tmp_file, &dest_bin).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&dest_bin, fs::Permissions::from_mode(0o755));
            }
        }
        let _ = fs::remove_file(&tmp_file);
        println!("installed {} {version}", spec.name);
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

    Ok(ExitCode::SUCCESS)
}

fn tool_exe_name(name: &str, is_windows: bool) -> String {
    if is_windows {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn find_extracted_tool_binary(tool_dir: &Path, name: &str, is_windows: bool) -> Option<PathBuf> {
    let exe = tool_exe_name(name, is_windows);
    [tool_dir.join(&exe), tool_dir.join("bin").join(&exe)]
        .into_iter()
        .find(|candidate| candidate.is_file())
}

fn expose_tool_binary(
    src_bin: &Path,
    bin_dir: &Path,
    name: &str,
    is_windows: bool,
) -> Result<PathBuf, String> {
    fs::create_dir_all(bin_dir).map_err(|e| e.to_string())?;
    let dest_bin = bin_dir.join(tool_exe_name(name, is_windows));
    if dest_bin.symlink_metadata().is_ok() {
        remove_or_tombstone(&dest_bin).map_err(|e| e.to_string())?;
    }
    if fs::hard_link(src_bin, &dest_bin).is_err() {
        fs::copy(src_bin, &dest_bin).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o755);
        let _ = fs::set_permissions(src_bin, perms.clone());
        let _ = fs::set_permissions(&dest_bin, perms);
    }
    Ok(dest_bin)
}

fn has_avx2() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "bloodup-tools-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_flat_and_bin_layout_tool_binaries() {
        let flat = temp_dir("flat");
        let flat_bin = flat.join("bwc.exe");
        fs::write(&flat_bin, b"bwc-flat").unwrap();
        assert_eq!(
            find_extracted_tool_binary(&flat, "bwc", true),
            Some(flat_bin)
        );
        assert_eq!(find_extracted_tool_binary(&flat, "bwc", false), None);
        let _ = fs::remove_dir_all(&flat);

        let nested = temp_dir("nested");
        let nested_bin = nested.join("bin").join("bwc");
        fs::create_dir_all(nested_bin.parent().unwrap()).unwrap();
        fs::write(&nested_bin, b"bwc-bin").unwrap();
        assert_eq!(
            find_extracted_tool_binary(&nested, "bwc", false),
            Some(nested_bin)
        );
        let _ = fs::remove_dir_all(&nested);

        let missing = temp_dir("missing");
        assert_eq!(find_extracted_tool_binary(&missing, "bwc", true), None);
        let _ = fs::remove_dir_all(&missing);
    }

    #[test]
    fn exposes_and_replaces_tool_binary_in_bin_dir() {
        let root = temp_dir("expose");
        let src_dir = root.join("tools").join("bwc");
        let bin_dir = root.join("bin");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&bin_dir).unwrap();

        let src_v1 = src_dir.join("bwc.exe");
        fs::write(&src_v1, b"version-1").unwrap();
        let dest = expose_tool_binary(&src_v1, &bin_dir, "bwc", true).unwrap();
        assert_eq!(dest, bin_dir.join("bwc.exe"));
        assert_eq!(fs::read(&dest).unwrap(), b"version-1");

        let src_v2_dir = root.join("tools").join("bwc-new");
        fs::create_dir_all(&src_v2_dir).unwrap();
        let src_v2 = src_v2_dir.join("bwc.exe");
        fs::write(&src_v2, b"version-2").unwrap();
        let dest2 = expose_tool_binary(&src_v2, &bin_dir, "bwc", true).unwrap();
        assert_eq!(dest2, dest);
        assert_eq!(fs::read(&dest2).unwrap(), b"version-2");

        let _ = fs::remove_dir_all(&root);
    }
}
