use bloodup_core::{BloodVersion, Target};
use serde::Deserialize;

use crate::client::{NetError, Result};

#[derive(Debug, Clone, Deserialize)]
pub struct GithubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub html_url: Option<String>,
}

pub fn parse_github_latest_tag(json_text: &str) -> Result<BloodVersion> {
    let rel: GithubRelease =
        serde_json::from_str(json_text).map_err(|e| NetError::InvalidManifest(e.to_string()))?;
    BloodVersion::parse_str(&rel.tag_name).map_err(|e| NetError::InvalidManifest(e.to_string()))
}

pub fn github_latest_api_url(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases/latest")
}

pub fn github_asset_url(repo: &str, version: BloodVersion, target: Target) -> Result<String> {
    let asset = target
        .blood_archive_name(version)
        .map_err(|e| NetError::MissingTarget(e.to_string()))?;
    Ok(format!(
        "https://github.com/{repo}/releases/download/{}/{asset}",
        version.tag()
    ))
}

pub fn github_checksums_url(repo: &str, version: BloodVersion, filename: &str) -> String {
    format!(
        "https://github.com/{repo}/releases/download/{}/{filename}",
        version.tag()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_github_urls_and_parses_tag() {
        let v = parse_github_latest_tag(r#"{"tag_name":"v0.0.27"}"#).unwrap();
        assert_eq!(v.to_string(), "0.0.27");
        assert_eq!(
            github_asset_url("anomalyco/blood", v, Target::LinuxArm64).unwrap(),
            "https://github.com/anomalyco/blood/releases/download/v0.0.27/blood-0.0.27-linux-arm64.tar.gz"
        );
        assert_eq!(
            github_checksums_url("anomalyco/blood", v, "SHA256SUMS.txt"),
            "https://github.com/anomalyco/blood/releases/download/v0.0.27/SHA256SUMS.txt"
        );
    }
}
