use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};
use crate::version::BloodVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Target {
    LinuxX64,
    LinuxX64Baseline,
    LinuxArm64,
    MacosArm64,
    WindowsX64,
}

impl Target {
    pub fn detect_host() -> Result<Self> {
        let os = std::env::consts::OS;
        let arch = std::env::consts::ARCH;
        match (os, arch) {
            ("linux", "x86_64") => Ok(Self::LinuxX64),
            ("linux", "aarch64") => Ok(Self::LinuxArm64),
            ("macos", "aarch64") => Ok(Self::MacosArm64),
            ("windows", "x86_64") => Ok(Self::WindowsX64),
            ("macos", "x86_64") => Err(CoreError::UnsupportedTarget(
                "macos-x86_64 (Intel Mac has no prebuilt Blood releases yet)".into(),
            )),
            ("windows", "aarch64") => Err(CoreError::UnsupportedTarget(
                "windows-aarch64 (no prebuilt Windows ARM64 Blood release yet; x64 emulation may work)".into(),
            )),
            _ => Err(CoreError::UnsupportedTarget(format!("{os}-{arch}"))),
        }
    }

    pub fn from_spec(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "linux-x64" | "linux-x86_64" | "x86_64-unknown-linux-gnu" => Ok(Self::LinuxX64),
            "linux-x64-baseline" | "linux-x86_64-baseline" => Ok(Self::LinuxX64Baseline),
            "linux-arm64" | "linux-aarch64" | "aarch64-unknown-linux-gnu" => Ok(Self::LinuxArm64),
            "macos-arm64" | "darwin-arm64" | "aarch64-apple-darwin" => Ok(Self::MacosArm64),
            "windows-x64" | "windows-x86_64" | "x86_64-pc-windows-msvc" => Ok(Self::WindowsX64),
            other => Err(CoreError::UnsupportedTarget(other.to_string())),
        }
    }

    /// Key used inside `anoma.ly/release/<app>/cli/stable.json`.
    pub fn anomaly_key(&self) -> &'static str {
        match self {
            Self::LinuxX64 => "linux-x64",
            Self::LinuxX64Baseline => "linux-x64-baseline",
            Self::LinuxArm64 => "linux-arm64",
            Self::MacosArm64 => "macos-arm64",
            Self::WindowsX64 => "windows-x64",
        }
    }

    /// Target segment used in GitHub Release asset filenames.
    pub fn github_triple(&self) -> Result<&'static str> {
        match self {
            Self::LinuxX64 => Ok("linux-x86_64"),
            Self::LinuxArm64 => Ok("linux-arm64"),
            Self::MacosArm64 => Ok("macos-arm64"),
            Self::WindowsX64 => Ok("windows-x86_64"),
            Self::LinuxX64Baseline => Err(CoreError::UnsupportedTarget(
                "linux-x64-baseline is only published for Blood CLI tools, not the compiler".into(),
            )),
        }
    }

    pub fn archive_ext(&self) -> &'static str {
        match self {
            Self::WindowsX64 => "zip",
            _ => "tar.gz",
        }
    }

    pub fn exe_ext(&self) -> &'static str {
        match self {
            Self::WindowsX64 => ".exe",
            _ => "",
        }
    }

    pub fn is_windows(&self) -> bool {
        matches!(self, Self::WindowsX64)
    }

    pub fn blood_archive_name(&self, version: BloodVersion) -> Result<String> {
        Ok(format!(
            "blood-{version}-{}.{}",
            self.github_triple()?,
            self.archive_ext()
        ))
    }

    pub fn supports_compiler(&self) -> bool {
        !matches!(self, Self::LinuxX64Baseline)
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.anomaly_key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_expected_archive_names() {
        let v = BloodVersion::parse_str("0.0.27").unwrap();
        assert_eq!(
            Target::WindowsX64.blood_archive_name(v).unwrap(),
            "blood-0.0.27-windows-x86_64.zip"
        );
        assert_eq!(
            Target::LinuxX64.blood_archive_name(v).unwrap(),
            "blood-0.0.27-linux-x86_64.tar.gz"
        );
        assert_eq!(
            Target::LinuxArm64.blood_archive_name(v).unwrap(),
            "blood-0.0.27-linux-arm64.tar.gz"
        );
        assert_eq!(
            Target::MacosArm64.blood_archive_name(v).unwrap(),
            "blood-0.0.27-macos-arm64.tar.gz"
        );
        assert!(Target::LinuxX64Baseline.blood_archive_name(v).is_err());
    }

    #[test]
    fn parses_target_aliases() {
        assert_eq!(
            Target::from_spec("x86_64-pc-windows-msvc").unwrap(),
            Target::WindowsX64
        );
        assert_eq!(
            Target::from_spec("darwin-arm64").unwrap(),
            Target::MacosArm64
        );
        assert_eq!(
            Target::from_spec("linux-x64-baseline").unwrap(),
            Target::LinuxX64Baseline
        );
        assert!(Target::from_spec("macos-x86_64").is_err());
    }
}
