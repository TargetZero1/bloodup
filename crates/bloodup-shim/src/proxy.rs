use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use bloodup_core::BloodPaths;

use crate::resolve::resolve_active_toolchain;

pub const PROXIED_NAMES: &[&str] = &["blood", "bdev", "blood-dev"];

pub fn is_proxied_name(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    PROXIED_NAMES.contains(&lower.as_str())
}

/// Checks `argv[0]`. If invoked through a proxy shim (`blood`, `bdev`, `blood-dev`),
/// resolves the active toolchain and forwards execution, returning `Some(exit_code)`.
pub fn maybe_dispatch_proxy() -> Option<ExitCode> {
    let arg0 = env::args_os().next()?;
    let stem = Path::new(&arg0)
        .file_stem()
        .and_then(|s| s.to_str())?
        .to_ascii_lowercase();
    if !is_proxied_name(&stem) {
        return None;
    }

    let paths = match BloodPaths::resolve() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("bloodup shim error: {e}");
            return Some(ExitCode::from(1));
        }
    };
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(resolved) = resolve_active_toolchain(&paths, &cwd) else {
        eprintln!("bloodup: no Blood toolchain installed. Run `bloodup install latest`.");
        return Some(ExitCode::from(1));
    };

    let target_bin = resolve_tool_binary(&paths, resolved.version, &stem);
    if !target_bin.is_file() {
        eprintln!(
            "bloodup: toolchain {} is not installed (expected {}). Run `bloodup install {}`.",
            resolved.version,
            target_bin.display(),
            resolved.version
        );
        return Some(ExitCode::from(1));
    }

    let args: Vec<_> = env::args_os().skip(1).collect();
    let status = Command::new(&target_bin)
        .args(args)
        .env("BLOOD_TOOLCHAIN_ACTIVE", "1")
        .status();
    match status {
        Ok(s) => {
            let code = s.code().unwrap_or(1).clamp(0, 255) as u8;
            Some(ExitCode::from(code))
        }
        Err(e) => {
            eprintln!("bloodup: failed to launch {}: {e}", target_bin.display());
            Some(ExitCode::from(1))
        }
    }
}

fn resolve_tool_binary(
    paths: &BloodPaths,
    version: bloodup_core::BloodVersion,
    stem: &str,
) -> PathBuf {
    let dir = paths.toolchain_dir(version);
    if cfg!(windows) {
        let name = match stem {
            "blood-dev" | "bdev" => "bdev.exe",
            _ => "blood.exe",
        };
        dir.join("bin").join(name)
    } else {
        let name = match stem {
            "bdev" | "blood-dev" => "blood-dev",
            _ => "blood",
        };
        dir.join(name)
    }
}

/// Ensures proxy shims in `<root>/bin/` match the running `bloodup` executable
/// using hardlinks first (no Windows admin/dev mode needed), falling back to copy.
pub fn sync_shims(paths: &BloodPaths, self_exe: &Path) -> std::io::Result<Vec<PathBuf>> {
    fs::create_dir_all(&paths.bin_dir)?;
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let mut created = Vec::new();
    for name in PROXIED_NAMES {
        let shim_path = paths.bin_dir.join(format!("{name}{ext}"));
        if shim_path.exists() {
            // Keep existing file if identical path; otherwise refresh.
            if shim_path == self_exe {
                continue;
            }
            let _ = fs::remove_file(&shim_path);
        }
        if fs::hard_link(self_exe, &shim_path).is_err() {
            fs::copy(self_exe, &shim_path)?;
        }
        created.push(shim_path);
    }
    Ok(created)
}
