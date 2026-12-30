use std::collections::BTreeMap;

use bloodup_core::{BloodVersion, Target};
use serde::Deserialize;

use crate::client::{NetError, Result};

/// Schema v1 manifest served by `https://anoma.ly/release/<app>/cli/stable.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct AnomalyManifest {
    pub schema: u32,
    pub app: String,
    pub artifact: String,
    pub channel: String,
    #[serde(default)]
    pub published_at: Option<String>,
    pub release: AnomalyRelease,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnomalyRelease {
    pub version: String,
    #[serde(default)]
    pub rollout_percent: Option<u32>,
    #[serde(default)]
    pub targets: BTreeMap<String, AnomalyTarget>,
    #[serde(default)]
    pub notes_url: Option<String>,
    #[serde(default)]
    pub revoked_versions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnomalyTarget {
    pub url: String,
    #[serde(default)]
    pub size: Option<u64>,
    pub sha256: String,
}

impl AnomalyManifest {
    pub fn parsed_version(&self) -> Result<BloodVersion> {
        BloodVersion::parse_str(&self.release.version)
            .map_err(|e| NetError::InvalidManifest(e.to_string()))
    }

    pub fn ensure_not_revoked(&self) -> Result<()> {
        let ver = self.release.version.trim().trim_start_matches('v');
        if self
            .release
            .revoked_versions
            .iter()
            .any(|r| r.trim().trim_start_matches('v') == ver)
        {
            return Err(NetError::RevokedVersion(ver.to_string()));
        }
        Ok(())
    }

    pub fn resolve_target(&self, base_url: &str, target: Target) -> Result<(String, String)> {
        self.ensure_not_revoked()?;
        let entry = self
            .release
            .targets
            .get(target.anomaly_key())
            .ok_or_else(|| NetError::MissingTarget(target.anomaly_key().to_string()))?;
        let url = if entry.url.starts_with("https://") {
            entry.url.clone()
        } else {
            let base = base_url.trim_end_matches('/');
            let rel = entry.url.trim_start_matches('/');
            format!("{base}/{rel}")
        };
        Ok((url, entry.sha256.to_ascii_lowercase()))
    }
}

pub fn parse_anomaly_manifest(json_text: &str) -> Result<AnomalyManifest> {
    let manifest: AnomalyManifest =
        serde_json::from_str(json_text).map_err(|e| NetError::InvalidManifest(e.to_string()))?;
    if manifest.schema != 1 {
        return Err(NetError::InvalidManifest(format!(
            "unsupported manifest schema version: {}",
            manifest.schema
        )));
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "schema": 1,
        "app": "blood",
        "artifact": "cli",
        "channel": "stable",
        "release": {
            "version": "0.0.27",
            "rollout_percent": 100,
            "targets": {
                "windows-x64": {
                    "url": "/release/blood/files/abc/blood-0.0.27-windows-x86_64.zip",
                    "size": 129353260,
                    "sha256": "ABCDEF"
                }
            },
            "revoked_versions": ["0.0.20"]
        }
    }"#;

    #[test]
    fn parses_schema_v1_and_resolves_relative_url() {
        let m = parse_anomaly_manifest(SAMPLE).unwrap();
        assert_eq!(m.parsed_version().unwrap().to_string(), "0.0.27");
        let (url, sha) = m
            .resolve_target("https://anoma.ly", Target::WindowsX64)
            .unwrap();
        assert_eq!(
            url,
            "https://anoma.ly/release/blood/files/abc/blood-0.0.27-windows-x86_64.zip"
        );
        assert_eq!(sha, "abcdef");
        assert!(
            m.resolve_target("https://anoma.ly", Target::LinuxArm64)
                .is_err()
        );
    }

    #[test]
    fn rejects_revoked_version() {
        let revoked = SAMPLE.replace("\"0.0.20\"", "\"0.0.27\"");
        let m = parse_anomaly_manifest(&revoked).unwrap();
        assert!(matches!(
            m.resolve_target("https://anoma.ly", Target::WindowsX64),
            Err(NetError::RevokedVersion(_))
        ));
    }
}
