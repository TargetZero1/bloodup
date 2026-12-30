pub mod anomaly;
pub mod client;
pub mod github;

pub use anomaly::{AnomalyManifest, AnomalyRelease, AnomalyTarget, parse_anomaly_manifest};
pub use client::{DEFAULT_RELEASE_BASE, MAX_DOWNLOAD_BYTES, NetClient, NetError, Result};
pub use github::{GithubRelease, github_asset_url, github_checksums_url, parse_github_latest_tag};
