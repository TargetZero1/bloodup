use std::fs;
use std::process::ExitCode;

use bloodup_core::{BloodPaths, dir_size_bytes};
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum CacheCmd {
    /// Show Blood cache directory paths and sizes
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Prune temporary and cached object directories
    Prune {
        #[arg(long)]
        dry_run: bool,
        #[arg(long, default_value_t = 10)]
        max_gb: u64,
    },
}

pub fn run(cmd: CacheCmd) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    match cmd {
        CacheCmd::Status { json } => {
            let total = dir_size_bytes(&paths.cache_root);
            let pkgs = dir_size_bytes(&paths.pkgs_cache_dir());
            let objs = dir_size_bytes(&paths.objs_cache_dir());
            let k2_std = dir_size_bytes(&paths.k2_std_cache_dir());
            if json {
                let val = serde_json::json!({
                    "root": paths.cache_root.display().to_string(),
                    "pkgs_path": paths.pkgs_cache_dir().display().to_string(),
                    "total_bytes": total,
                    "pkgs_bytes": pkgs,
                    "objs_bytes": objs,
                    "k2_std_bytes": k2_std,
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "cache root: {} ({})",
                    paths.cache_root.display(),
                    fmt_mb(total)
                );
                println!(
                    "  v1/pkgs : {} ({})",
                    paths.pkgs_cache_dir().display(),
                    fmt_mb(pkgs)
                );
                println!(
                    "  objs    : {} ({})",
                    paths.objs_cache_dir().display(),
                    fmt_mb(objs)
                );
                println!(
                    "  k2-std  : {} ({})",
                    paths.k2_std_cache_dir().display(),
                    fmt_mb(k2_std)
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        CacheCmd::Prune { dry_run, max_gb } => {
            let total = dir_size_bytes(&paths.cache_root);
            let limit = max_gb.saturating_mul(1024 * 1024 * 1024);
            if !dry_run {
                let reaped = bloodup_archive::reap_tombstones(&paths.toolchains_dir);
                if reaped > 0 {
                    println!(
                        "reaped {reaped} tombstone directory(ies) from {}",
                        paths.toolchains_dir.display()
                    );
                }
            }
            if total <= limit {
                println!(
                    "cache is within budget ({} <= {} GiB); nothing to prune",
                    fmt_mb(total),
                    max_gb
                );
                return Ok(ExitCode::SUCCESS);
            }
            let tmp_dir = paths.cache_root.join("v1").join("tmp");
            let objs_dir = paths.objs_cache_dir();
            for dir in [tmp_dir, objs_dir] {
                if !dir.exists() {
                    continue;
                }
                let size = dir_size_bytes(&dir);
                if dry_run {
                    println!("would remove {} ({})", dir.display(), fmt_mb(size));
                } else {
                    fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
                    println!("removed {} ({})", dir.display(), fmt_mb(size));
                }
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn fmt_mb(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
}
