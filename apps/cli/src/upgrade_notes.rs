use std::fs;
use std::path::{Path, PathBuf};

use bloodup_core::{BloodPaths, BloodVersion, write_atomic};

/// Summarizes `api-diff.txt` line counts (added `+`, removed `-`, changed `~`).
pub fn summarize_api_diff(text: &str) -> (usize, usize, usize) {
    let mut added = 0usize;
    let mut removed = 0usize;
    let mut changed = 0usize;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('+') && !trimmed.starts_with("+++") {
            added += 1;
        } else if trimmed.starts_with('-') && !trimmed.starts_with("---") {
            removed += 1;
        } else if trimmed.starts_with('~') {
            changed += 1;
        }
    }
    (added, removed, changed)
}

/// Prints a concise upgrade digest from an installed toolchain's `UPGRADE.md` and `api-diff.txt`
/// (plus a reminder when a `.blood-version` file exists, since `blood rewrite --apply` skips it).
pub fn print_upgrade_notes(paths: &BloodPaths, version: BloodVersion, cwd: &Path) {
    let tc_dir = paths.toolchain_dir(version);
    let migrations_dir = if cfg!(windows) {
        tc_dir.join("share").join("blood").join("migrations")
    } else {
        tc_dir.join("share").join("migrations")
    };

    let upgrade_md = migrations_dir.join("UPGRADE.md");
    if let Ok(text) = fs::read_to_string(&upgrade_md) {
        println!("\nupgrade notes ({}):", upgrade_md.display());
        for line in text.lines().take(24) {
            println!("  {line}");
        }
        let total_lines = text.lines().count();
        if total_lines > 24 {
            println!("  ... ({} more lines in UPGRADE.md)", total_lines - 24);
        }
    }

    let api_diff = migrations_dir.join("api-diff.txt");
    if let Ok(text) = fs::read_to_string(&api_diff) {
        let (added, removed, changed) = summarize_api_diff(&text);
        println!(
            "api diff summary: +{added} added, -{removed} removed, ~{changed} changed ({})",
            api_diff.display()
        );
    }

    if let Some(dot) = find_dot_blood_version(cwd) {
        println!(
            "note: found {} (blood rewrite --apply does not update .blood-version automatically; bump it to {version} if upgrading this repo)",
            dot.display()
        );
    }
}

/// Refreshes the local agent `SKILL.md` from an installed toolchain (`#3980`).
pub fn sync_skill_md(
    paths: &BloodPaths,
    version: BloodVersion,
    dest_override: Option<&Path>,
) -> Result<PathBuf, String> {
    let tc_dir = paths.toolchain_dir(version);
    let src = if cfg!(windows) {
        tc_dir
            .join("share")
            .join("blood")
            .join("skill")
            .join("SKILL.md")
    } else {
        tc_dir.join("share").join("skill").join("SKILL.md")
    };
    if !src.is_file() {
        return Err(format!(
            "SKILL.md not found inside Blood {version} at {}",
            src.display()
        ));
    }
    let dest = match dest_override {
        Some(p) => p.to_path_buf(),
        None => default_skill_dest()?,
    };
    let bytes = fs::read(&src).map_err(|e| e.to_string())?;
    write_atomic(&dest, &bytes).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn default_skill_dest() -> Result<PathBuf, String> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or("could not determine user home directory")?;
    Ok(PathBuf::from(home)
        .join(".agents")
        .join("skills")
        .join("blood")
        .join("SKILL.md"))
}

fn find_dot_blood_version(start: &Path) -> Option<PathBuf> {
    let mut cur = start.to_path_buf();
    loop {
        let candidate = cur.join(".blood-version");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !cur.pop() {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_api_diff_counts() {
        let sample = "+++ new\n--- old\n+ fn a()\n+ fn b()\n- fn c()\n~ fn d()\n unchanged\n";
        assert_eq!(summarize_api_diff(sample), (2, 1, 1));
    }
}
