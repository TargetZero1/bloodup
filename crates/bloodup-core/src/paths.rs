use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{CoreError, Result};
use crate::version::BloodVersion;

/// Resolved filesystem layout aligned with `anomalyco/blood`'s native dispatcher.
#[derive(Debug, Clone)]
pub struct BloodPaths {
    /// Root dir (`~/.blood` on POSIX, `%LOCALAPPDATA%\Blood` on Windows).
    pub root: PathBuf,
    /// Hardcoded native root that `dispatch.blood` uses (for `#3492` checks).
    pub native_root: PathBuf,
    /// Multi-version toolchains directory (`<root>/toolchains`).
    pub toolchains_dir: PathBuf,
    /// Proxy shim bin directory (`<root>/bin`).
    pub bin_dir: PathBuf,
    /// Staging/temp directory (`<root>/tmp`).
    pub tmp_dir: PathBuf,
    /// Settings file (`<root>/settings.toml`).
    pub settings_path: PathBuf,
    /// Installed Blood CLI suite tools dir (`<root>/tools`).
    pub tools_dir: PathBuf,
    /// Blood cache root (`~/.cache/blood` or `%LOCALAPPDATA%\blood\cache`).
    pub cache_root: PathBuf,
}

impl BloodPaths {
    pub fn resolve() -> Result<Self> {
        let native_root = default_native_root()?;
        let root = match std::env::var_os("BLOOD_HOME").filter(|v| !v.is_empty()) {
            Some(custom) => PathBuf::from(custom),
            None => native_root.clone(),
        };
        let cache_root = default_cache_root()?;
        Ok(Self::from_roots(root, native_root, cache_root))
    }

    pub fn from_roots(root: PathBuf, native_root: PathBuf, cache_root: PathBuf) -> Self {
        Self {
            toolchains_dir: root.join("toolchains"),
            bin_dir: root.join("bin"),
            tmp_dir: root.join("tmp"),
            settings_path: root.join("settings.toml"),
            tools_dir: root.join("tools"),
            root,
            native_root,
            cache_root,
        }
    }

    pub fn toolchain_dir(&self, version: BloodVersion) -> PathBuf {
        self.toolchains_dir.join(version.dir_name())
    }

    pub fn toolchain_blood_bin(&self, version: BloodVersion) -> PathBuf {
        let dir = self.toolchain_dir(version);
        if cfg!(windows) {
            dir.join("bin").join("blood.exe")
        } else {
            dir.join("blood")
        }
    }

    pub fn toolchain_sysroot_sentinel(&self, version: BloodVersion) -> PathBuf {
        let dir = self.toolchain_dir(version);
        if cfg!(windows) {
            dir.join("share")
                .join("blood")
                .join("std-store")
                .join("sysroot.k2")
        } else {
            dir.join("std-store").join("sysroot.k2")
        }
    }

    /// Correct v0.0.23+ package cache (`v1/pkgs`, fixing upstream `#12527`).
    pub fn pkgs_cache_dir(&self) -> PathBuf {
        self.cache_root.join("v1").join("pkgs")
    }

    pub fn objs_cache_dir(&self) -> PathBuf {
        self.cache_root.join("objs")
    }

    pub fn k2_std_cache_dir(&self) -> PathBuf {
        self.cache_root.join("k2-std")
    }

    pub fn blood_home_mismatch(&self) -> bool {
        self.root != self.native_root
    }

    pub fn load_settings(&self) -> Settings {
        let Ok(text) = fs::read_to_string(&self.settings_path) else {
            return Settings::default();
        };
        Settings::parse(&text)
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        write_atomic(&self.settings_path, settings.render().as_bytes())
    }

    pub fn list_installed(&self) -> Vec<BloodVersion> {
        let Ok(entries) = fs::read_dir(&self.toolchains_dir) else {
            return Vec::new();
        };
        let mut versions = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if name_str.starts_with('.') {
                continue;
            }
            if let Ok(v) = BloodVersion::parse_str(name_str)
                && self.toolchain_blood_bin(v).is_file()
            {
                versions.push(v);
            }
        }
        versions.sort();
        versions
    }
}

fn default_native_root() -> Result<PathBuf> {
    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA").ok_or(CoreError::MissingHomeDir)?;
        Ok(PathBuf::from(base).join("Blood"))
    } else {
        let home = std::env::var_os("HOME").ok_or(CoreError::MissingHomeDir)?;
        Ok(PathBuf::from(home).join(".blood"))
    }
}

fn default_cache_root() -> Result<PathBuf> {
    if let Some(custom) = std::env::var_os("BLOOD_CACHE_DIR").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(custom));
    }
    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA").ok_or(CoreError::MissingHomeDir)?;
        Ok(PathBuf::from(base).join("blood").join("cache"))
    } else if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        Ok(PathBuf::from(xdg).join("blood"))
    } else {
        let home = std::env::var_os("HOME").ok_or(CoreError::MissingHomeDir)?;
        Ok(PathBuf::from(home).join(".cache").join("blood"))
    }
}

/// Minimal key-value settings persisted in `settings.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub default_toolchain: Option<BloodVersion>,
}

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            if key.trim() == "default_toolchain" {
                let unquoted = val.trim().trim_matches('"');
                settings.default_toolchain = BloodVersion::parse_str(unquoted).ok();
            }
        }
        settings
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        if let Some(v) = self.default_toolchain {
            out.push_str(&format!("default_toolchain = \"{v}\"\n"));
        }
        out
    }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|source| CoreError::Io {
        path: parent.to_path_buf(),
        source,
    })?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = parent.join(format!(".bloodup-tmp-{}-{nonce}", std::process::id()));
    {
        let mut file = fs::File::create(&tmp).map_err(|source| CoreError::Io {
            path: tmp.clone(),
            source,
        })?;
        file.write_all(bytes).map_err(|source| CoreError::Io {
            path: tmp.clone(),
            source,
        })?;
        file.sync_all().map_err(|source| CoreError::Io {
            path: tmp.clone(),
            source,
        })?;
    }
    fs::rename(&tmp, path).map_err(|source| {
        let _ = fs::remove_file(&tmp);
        CoreError::Io {
            path: path.to_path_buf(),
            source,
        }
    })
}

pub fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        total = total.saturating_add(dir_size_bytes(&entry.path()));
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            default_toolchain: Some(BloodVersion::parse_str("0.0.27").unwrap()),
        };
        let rendered = s.render();
        assert_eq!(Settings::parse(&rendered), s);
    }

    #[test]
    fn detects_blood_home_mismatch() {
        let p = BloodPaths::from_roots(
            PathBuf::from("/tmp/custom-blood"),
            PathBuf::from("/home/u/.blood"),
            PathBuf::from("/home/u/.cache/blood"),
        );
        assert!(p.blood_home_mismatch());
        assert_eq!(
            p.pkgs_cache_dir(),
            PathBuf::from("/home/u/.cache/blood/v1/pkgs")
        );
    }
}
