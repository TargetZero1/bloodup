use std::fs;
use std::process::ExitCode;

use bloodup_archive::{ExtractOptions, extract_toolchain};
use bloodup_core::{BloodPaths, TOOL_CATALOG, Target, find_tool};
use bloodup_net::{NetClient, parse_anomaly_manifest, thorn_v2_sig_url, verify_thorn_v2_signature};
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum ToolsCmd {
    /// List thorn and the 11 first-party Blood CLI tools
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
    fs::create_dir_all(&paths.bin_dir).map_err(|e| e.to_string())?;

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
        } else {
            let bin_name = if cfg!(windows) {
                format!("{}.exe", spec.name)
            } else {
                spec.name.to_string()
            };
            let dest_bin = paths.bin_dir.join(bin_name);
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
    Ok(ExitCode::SUCCESS)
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
