use std::path::{Path, PathBuf};
use std::process::Command;

use bloodup_core::{BloodPaths, Target, dir_size_bytes};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckItem {
    pub id: &'static str,
    pub status: CheckStatus,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub target: String,
    pub checks: Vec<CheckItem>,
}

impl DoctorReport {
    pub fn has_failures(&self) -> bool {
        self.checks.iter().any(|c| c.status == CheckStatus::Fail)
    }

    pub fn pass_count(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| c.status == CheckStatus::Pass)
            .count()
    }

    pub fn warn_count(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| c.status == CheckStatus::Warn)
            .count()
    }

    pub fn fail_count(&self) -> usize {
        self.checks
            .iter()
            .filter(|c| c.status == CheckStatus::Fail)
            .count()
    }
}

pub fn run_doctor(paths: &BloodPaths, cwd: &Path) -> DoctorReport {
    let mut checks = Vec::new();
    let target_label = match Target::detect_host() {
        Ok(t) => {
            checks.push(CheckItem {
                id: "target",
                status: CheckStatus::Pass,
                summary: format!("Host target {t} has prebuilt Blood compiler releases"),
                fix: None,
            });
            t.to_string()
        }
        Err(e) => {
            checks.push(CheckItem {
                id: "target",
                status: CheckStatus::Fail,
                summary: e.to_string(),
                fix: Some("Use a supported host (linux-x64, linux-arm64, macos-arm64, windows-x64) or cross-compile".into()),
            });
            format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
        }
    };

    checks.push(check_cpu_avx2());
    checks.push(check_clang());
    checks.push(check_linker());
    checks.push(check_blood_home(paths));
    checks.push(check_path_shadowing(paths));
    checks.push(check_installed_toolchains(paths));
    checks.push(check_cache_health(paths, cwd));

    #[cfg(windows)]
    {
        checks.push(check_windows_msvc());
        checks.push(check_windows_ambient_include());
        checks.push(check_windows_long_paths());
    }

    #[cfg(target_os = "linux")]
    checks.push(check_linux_glibc());

    #[cfg(unix)]
    checks.push(check_posix_permissions(paths));

    DoctorReport {
        target: target_label,
        checks,
    }
}

fn check_cpu_avx2() -> CheckItem {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            CheckItem {
                id: "cpu-avx2",
                status: CheckStatus::Pass,
                summary: "CPU supports AVX2 (required by prebuilt x86-64 Blood compiler)".into(),
                fix: None,
            }
        } else {
            CheckItem {
                id: "cpu-avx2",
                status: CheckStatus::Fail,
                summary: "CPU lacks AVX2; prebuilt Blood compiler may crash with SIGILL (#4092)".into(),
                fix: Some("Use a linux-x64-baseline build for CLI tools or build the compiler from source with BLOOD_CPU=x86-64".into()),
            }
        }
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        CheckItem {
            id: "cpu-avx2",
            status: CheckStatus::Pass,
            summary: format!(
                "Non-x86 host ({}); AVX2 check not applicable",
                std::env::consts::ARCH
            ),
            fix: None,
        }
    }
}

fn check_clang() -> CheckItem {
    let Some(output) = run_version("clang", &["--version"]) else {
        let fix = if cfg!(windows) {
            "winget install LLVM.LLVM".to_string()
        } else if cfg!(target_os = "macos") {
            "xcode-select --install".to_string()
        } else {
            "Install clang 16+ (clang 19+ for pkg/ui)".to_string()
        };
        return CheckItem {
            id: "clang",
            status: CheckStatus::Warn,
            summary: "clang not found on PATH (needed to link Blood programs)".into(),
            fix: Some(fix),
        };
    };
    let major = parse_clang_major(&output);
    let is_apple = output.contains("Apple clang");
    let min_major = required_clang_major(std::env::consts::OS, std::env::consts::ARCH, is_apple);
    match major {
        Some(m) if m >= min_major => CheckItem {
            id: "clang",
            status: CheckStatus::Pass,
            summary: format!("clang {m} detected (minimum {min_major}+ for host)"),
            fix: None,
        },
        Some(m) => CheckItem {
            id: "clang",
            status: CheckStatus::Warn,
            summary: format!("clang {m} is older than required version {min_major}+ for this host"),
            fix: Some(format!(
                "Upgrade LLVM/Clang to {min_major}+ (19+ for pkg/ui)"
            )),
        },
        None => CheckItem {
            id: "clang",
            status: CheckStatus::Pass,
            summary: output
                .lines()
                .next()
                .unwrap_or("clang found")
                .trim()
                .to_string(),
            fix: None,
        },
    }
}

fn check_linker() -> CheckItem {
    if cfg!(windows) {
        if find_on_path("lld-link.exe").is_some() {
            return CheckItem {
                id: "linker",
                status: CheckStatus::Pass,
                summary: "lld-link.exe found on PATH".into(),
                fix: None,
            };
        }
        return CheckItem {
            id: "linker",
            status: CheckStatus::Warn,
            summary: "lld-link.exe not found on PATH".into(),
            fix: Some("winget install LLVM.LLVM".into()),
        };
    }
    let has_wasm_ld = find_on_path("wasm-ld").is_some();
    if has_wasm_ld {
        CheckItem {
            id: "linker",
            status: CheckStatus::Pass,
            summary: "wasm-ld found on PATH (native + WebAssembly linking ready)".into(),
            fix: None,
        }
    } else {
        CheckItem {
            id: "linker",
            status: CheckStatus::Warn,
            summary: "wasm-ld not found on PATH (only needed for WebAssembly targets)".into(),
            fix: Some("Install lld / wasm-ld if targeting WebAssembly".into()),
        }
    }
}

fn check_blood_home(paths: &BloodPaths) -> CheckItem {
    if paths.blood_home_mismatch() {
        CheckItem {
            id: "blood-home",
            status: CheckStatus::Warn,
            summary: format!(
                "BLOOD_HOME ({}) differs from native dispatcher root ({}) (#3492)",
                paths.root.display(),
                paths.native_root.display()
            ),
            fix: Some("Unset BLOOD_HOME so Blood's built-in dispatcher and bloodup share the same toolchains directory".into()),
        }
    } else {
        CheckItem {
            id: "blood-home",
            status: CheckStatus::Pass,
            summary: format!(
                "Toolchain root aligned with Blood dispatcher ({})",
                paths.root.display()
            ),
            fix: None,
        }
    }
}

fn check_path_shadowing(paths: &BloodPaths) -> CheckItem {
    let exe_name = if cfg!(windows) { "blood.exe" } else { "blood" };
    let expected = paths.bin_dir.join(exe_name);
    let mut found = Vec::new();
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                found.push(candidate);
            }
        }
    }
    if found.is_empty() {
        return CheckItem {
            id: "path",
            status: CheckStatus::Warn,
            summary: format!("{} is not yet on PATH", paths.bin_dir.display()),
            fix: Some(format!("Add {} to your PATH", paths.bin_dir.display())),
        };
    }
    if found[0] == expected {
        CheckItem {
            id: "path",
            status: CheckStatus::Pass,
            summary: format!("blood resolves to {}", expected.display()),
            fix: None,
        }
    } else {
        CheckItem {
            id: "path",
            status: CheckStatus::Warn,
            summary: format!(
                "blood resolves to {} instead of {}",
                found[0].display(),
                expected.display()
            ),
            fix: Some(format!(
                "Place {} earlier in PATH than {}",
                paths.bin_dir.display(),
                found[0].parent().unwrap_or(Path::new(".")).display()
            )),
        }
    }
}

fn check_installed_toolchains(paths: &BloodPaths) -> CheckItem {
    let installed = paths.list_installed();
    if installed.is_empty() {
        return CheckItem {
            id: "toolchains",
            status: CheckStatus::Warn,
            summary: "No Blood toolchains installed via bloodup yet".into(),
            fix: Some("Run `bloodup install latest`".into()),
        };
    }
    let broken: Vec<_> = installed
        .iter()
        .filter(|v| {
            let sentinel = paths.toolchain_sysroot_sentinel(**v);
            !sentinel.is_file() || sentinel.metadata().map(|m| m.len()).unwrap_or(0) == 0
        })
        .map(ToString::to_string)
        .collect();
    if !broken.is_empty() {
        return CheckItem {
            id: "toolchains",
            status: CheckStatus::Fail,
            summary: format!(
                "Missing/empty std-store/sysroot.k2 in: {} (#11881)",
                broken.join(", ")
            ),
            fix: Some(format!(
                "Reinstall affected version(s): bloodup install {}",
                broken[0]
            )),
        };
    }
    CheckItem {
        id: "toolchains",
        status: CheckStatus::Pass,
        summary: format!(
            "{} toolchain(s) healthy: {}",
            installed.len(),
            installed
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        fix: None,
    }
}

fn check_cache_health(paths: &BloodPaths, cwd: &Path) -> CheckItem {
    let legacy = cwd.join(".blood").join("store");
    if legacy.exists() {
        return CheckItem {
            id: "cache",
            status: CheckStatus::Warn,
            summary: format!(
                "Legacy cache directory detected at {} (unused since v0.0.23)",
                legacy.display()
            ),
            fix: Some("Delete the legacy .blood/store folder to reclaim disk space".into()),
        };
    }
    let bytes = dir_size_bytes(&paths.cache_root);
    let mb = bytes as f64 / (1024.0 * 1024.0);
    CheckItem {
        id: "cache",
        status: CheckStatus::Pass,
        summary: format!(
            "Cache at {} ({mb:.1} MiB; pkgs path: v1/pkgs)",
            paths.cache_root.display()
        ),
        fix: None,
    }
}

#[cfg(windows)]
fn check_windows_msvc() -> CheckItem {
    let pf86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);
    let vswhere = pf86.map(|p| {
        p.join("Microsoft Visual Studio")
            .join("Installer")
            .join("vswhere.exe")
    });
    let Some(vswhere_path) = vswhere.filter(|p| p.is_file()) else {
        return CheckItem {
            id: "windows-msvc",
            status: CheckStatus::Warn,
            summary: "vswhere.exe not found; could not confirm MSVC C++ Build Tools".into(),
            fix: Some("winget install Microsoft.VisualStudio.2022.BuildTools --override \"--quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended\"".into()),
        };
    };
    let output = Command::new(vswhere_path)
        .args([
            "-products",
            "*",
            "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
            "-property",
            "installationPath",
        ])
        .output();
    match output {
        Ok(out) if out.status.success() && !String::from_utf8_lossy(&out.stdout).trim().is_empty() => {
            CheckItem {
                id: "windows-msvc",
                status: CheckStatus::Pass,
                summary: "MSVC C++ Build Tools detected via vswhere".into(),
                fix: None,
            }
        }
        _ => CheckItem {
            id: "windows-msvc",
            status: CheckStatus::Warn,
            summary: "MSVC C++ Build Tools workload missing".into(),
            fix: Some("winget install Microsoft.VisualStudio.2022.BuildTools --override \"--quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended\"".into()),
        },
    }
}

#[cfg(windows)]
fn check_windows_ambient_include() -> CheckItem {
    if let Some(val) = std::env::var_os("INCLUDE").filter(|v| !v.is_empty()) {
        CheckItem {
            id: "windows-include",
            status: CheckStatus::Warn,
            summary: format!(
                "Ambient INCLUDE env var is set ({} chars); this can break Clang MSVC auto-discovery (#7991)",
                val.len()
            ),
            fix: Some("Unset global INCLUDE outside Visual Studio developer shells".into()),
        }
    } else {
        CheckItem {
            id: "windows-include",
            status: CheckStatus::Pass,
            summary: "No conflicting ambient INCLUDE env var set".into(),
            fix: None,
        }
    }
}

#[cfg(windows)]
fn check_windows_long_paths() -> CheckItem {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let enabled = hklm
        .open_subkey("SYSTEM\\CurrentControlSet\\Control\\FileSystem")
        .and_then(|k| k.get_value::<u32, _>("LongPathsEnabled"))
        .unwrap_or(0);
    if enabled == 1 {
        CheckItem {
            id: "windows-long-paths",
            status: CheckStatus::Pass,
            summary: "Windows LongPathsEnabled is set to 1".into(),
            fix: None,
        }
    } else {
        CheckItem {
            id: "windows-long-paths",
            status: CheckStatus::Warn,
            summary: "Windows LongPathsEnabled is 0; deep build paths may fail with errno 2 (#2108)".into(),
            fix: Some("Run as Admin: reg add HKLM\\SYSTEM\\CurrentControlSet\\Control\\FileSystem /v LongPathsEnabled /t REG_DWORD /d 1 /f".into()),
        }
    }
}

#[cfg(target_os = "linux")]
fn check_linux_glibc() -> CheckItem {
    let Some(out) = run_version("ldd", &["--version"]) else {
        return CheckItem {
            id: "linux-glibc",
            status: CheckStatus::Warn,
            summary: "Could not determine glibc version (musl/Alpine is unsupported by prebuilt Blood compiler)".into(),
            fix: None,
        };
    };
    if out.to_ascii_lowercase().contains("musl") {
        CheckItem {
            id: "linux-glibc",
            status: CheckStatus::Fail,
            summary: "musl libc detected; prebuilt Blood compiler requires glibc 2.27+".into(),
            fix: Some("Use a glibc-based Linux container/host".into()),
        }
    } else {
        CheckItem {
            id: "linux-glibc",
            status: CheckStatus::Pass,
            summary: out
                .lines()
                .next()
                .unwrap_or("glibc detected")
                .trim()
                .to_string(),
            fix: None,
        }
    }
}

#[cfg(unix)]
fn check_posix_permissions(paths: &BloodPaths) -> CheckItem {
    use std::os::unix::fs::PermissionsExt;
    for dir in [&paths.root, &paths.cache_root] {
        if let Ok(meta) = std::fs::symlink_metadata(dir) {
            let mode = meta.permissions().mode();
            if (mode & 0o022) != 0 {
                return CheckItem {
                    id: "posix-perms",
                    status: CheckStatus::Warn,
                    summary: format!(
                        "{} is group/world writable (mode {:o}); Blood refuses insecure cache/toolchain dirs",
                        dir.display(),
                        mode & 0o777
                    ),
                    fix: Some(format!("chmod -R go-w {}", dir.display())),
                };
            }
        }
    }
    CheckItem {
        id: "posix-perms",
        status: CheckStatus::Pass,
        summary: "Toolchain and cache directory permissions look safe".into(),
        fix: None,
    }
}

/// Minimum Clang major version required by Blood v0.0.30+:
/// non-Windows AArch64 requires upstream Clang 18+ or Apple Clang 17+; other targets use 16+.
pub fn required_clang_major(os: &str, arch: &str, is_apple_clang: bool) -> u32 {
    if arch == "aarch64" && os != "windows" {
        if is_apple_clang { 17 } else { 18 }
    } else {
        16
    }
}

pub fn parse_clang_major(version_output: &str) -> Option<u32> {
    let first = version_output.lines().next()?;
    let idx = first.find("version ")?;
    let rest = &first[idx + 8..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u32>().ok()
}

fn run_version(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if combined.trim().is_empty() {
        None
    } else {
        Some(combined)
    }
}

fn find_on_path(binary: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_clang_major_versions() {
        assert_eq!(
            parse_clang_major("clang version 19.1.7 (https://...)"),
            Some(19)
        );
        assert_eq!(
            parse_clang_major("Apple clang version 16.0.0 (clang-1600)"),
            Some(16)
        );
        assert_eq!(parse_clang_major("unknown"), None);
    }

    #[test]
    fn enforces_v0_0_30_aarch64_clang_floors() {
        assert_eq!(required_clang_major("linux", "aarch64", false), 18);
        assert_eq!(required_clang_major("macos", "aarch64", true), 17);
        assert_eq!(required_clang_major("linux", "x86_64", false), 16);
        assert_eq!(required_clang_major("windows", "x86_64", false), 16);
    }

    #[test]
    fn doctor_flags_blood_home_mismatch() {
        let p = BloodPaths::from_roots(
            PathBuf::from("/tmp/alt-blood"),
            PathBuf::from("/home/u/.blood"),
            PathBuf::from("/home/u/.cache/blood"),
        );
        let item = check_blood_home(&p);
        assert_eq!(item.status, CheckStatus::Warn);
        assert!(item.summary.contains("#3492"));
    }
}
