use std::path::Path;

use bloodup_core::{BloodPaths, BloodVersion, PinSource, find_toolchain_pin};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveSource {
    EnvVar,
    WorkspacePin(String),
    PackagePin(String),
    DotBloodVersion(String),
    SettingsDefault,
    LatestInstalled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedToolchain {
    pub version: BloodVersion,
    pub source: ResolveSource,
}

/// Resolution precedence:
/// 1. `BLOOD_TOOLCHAIN` env var (numeric `X.Y.Z`)
/// 2. `workspace.blood` / `package.blood` `toolchain:` pin
/// 3. `.blood-version` file
/// 4. `settings.toml` default_toolchain
/// 5. Latest installed toolchain
pub fn resolve_active_toolchain(paths: &BloodPaths, cwd: &Path) -> Option<ResolvedToolchain> {
    if let Ok(raw) = std::env::var("BLOOD_TOOLCHAIN") {
        let trimmed = raw.trim();
        if !trimmed.is_empty()
            && !trimmed.eq_ignore_ascii_case("local")
            && let Ok(version) = BloodVersion::parse_str(trimmed)
        {
            return Some(ResolvedToolchain {
                version,
                source: ResolveSource::EnvVar,
            });
        }
    }

    if let Some(pin) = find_toolchain_pin(cwd) {
        let source = match pin.source {
            PinSource::WorkspaceBlood(p) => ResolveSource::WorkspacePin(p.display().to_string()),
            PinSource::PackageBlood(p) => ResolveSource::PackagePin(p.display().to_string()),
            PinSource::DotBloodVersion(p) => {
                ResolveSource::DotBloodVersion(p.display().to_string())
            }
        };
        return Some(ResolvedToolchain {
            version: pin.version,
            source,
        });
    }

    if let Some(version) = paths.load_settings().default_toolchain {
        return Some(ResolvedToolchain {
            version,
            source: ResolveSource::SettingsDefault,
        });
    }

    paths
        .list_installed()
        .into_iter()
        .last()
        .map(|version| ResolvedToolchain {
            version,
            source: ResolveSource::LatestInstalled,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bloodup_core::Settings;
    use std::fs;

    #[test]
    fn prefers_pin_over_settings_default() {
        let base = std::env::temp_dir().join(format!("bloodup-resolve-{}", std::process::id()));
        let root = base.join("blood");
        let work = base.join("proj");
        fs::create_dir_all(&work).unwrap();
        let paths = BloodPaths::from_roots(root.clone(), root, base.join("cache"));
        paths
            .save_settings(&Settings {
                default_toolchain: Some(BloodVersion::parse_str("0.0.25").unwrap()),
            })
            .unwrap();
        fs::write(work.join(".blood-version"), "0.0.27\n").unwrap();

        let res = resolve_active_toolchain(&paths, &work).unwrap();
        assert_eq!(res.version.to_string(), "0.0.27");
        assert!(matches!(res.source, ResolveSource::DotBloodVersion(_)));
        let _ = fs::remove_dir_all(&base);
    }
}
