use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const TOMBSTONE_PREFIX: &str = ".tombstone-";

/// Removes `dir` immediately when possible. If removal fails (for example, a running
/// Windows `blood.exe` holds memory-mapped `std-store` files open), renames it into a
/// `.tombstone-<pid>-<nonce>` sibling so future runs can reap it cleanly.
pub fn remove_or_tombstone(dir: &Path) -> std::io::Result<bool> {
    if !dir.exists() {
        return Ok(false);
    }
    if fs::remove_dir_all(dir).is_ok() {
        return Ok(false);
    }
    let parent = dir.parent().unwrap_or_else(|| Path::new("."));
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let name = format!("{TOMBSTONE_PREFIX}{}-{nonce}", std::process::id());
    let tomb = parent.join(name);
    fs::rename(dir, &tomb)?;
    Ok(true)
}

/// Opportunistically deletes unlocked `.tombstone-*` directories inside `parent_dir`.
/// Returns the number of tombstone directories successfully removed.
pub fn reap_tombstones(parent_dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(parent_dir) else {
        return 0;
    };
    let mut reaped = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if !name_str.starts_with(TOMBSTONE_PREFIX) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() && fs::remove_dir_all(&path).is_ok() {
            reaped += 1;
        }
    }
    reaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaps_tombstone_dirs_and_ignores_regular_dirs() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base =
            std::env::temp_dir().join(format!("bloodup-tomb-{}-{nonce}", std::process::id()));
        let keep = base.join("v0.0.28");
        let tomb = base.join(format!("{TOMBSTONE_PREFIX}999-123"));
        fs::create_dir_all(&keep).unwrap();
        fs::create_dir_all(&tomb).unwrap();
        fs::write(tomb.join("old.bin"), b"stale").unwrap();

        let removed = reap_tombstones(&base);
        assert_eq!(removed, 1);
        assert!(keep.exists());
        assert!(!tomb.exists());
        let _ = fs::remove_dir_all(&base);
    }
}
