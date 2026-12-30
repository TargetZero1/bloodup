use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

use bloodup_core::checksum::{MAX_CHECKSUM_FILE_BYTES, to_lower_hex};
use sha2::{Digest, Sha256};

pub const DEFAULT_RELEASE_BASE: &str = "https://anoma.ly";
pub const DEFAULT_GITHUB_REPO: &str = "anomalyco/blood";
pub const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug)]
pub enum NetError {
    InsecureUrl(String),
    Http(String),
    Io(io::Error),
    InvalidManifest(String),
    RevokedVersion(String),
    SizeLimitExceeded { limit: u64, actual: u64 },
    MissingTarget(String),
    ChecksumMismatch { expected: String, actual: String },
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsecureUrl(u) => write!(f, "refusing non-HTTPS URL: {u}"),
            Self::Http(msg) => write!(f, "network error: {msg}"),
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::InvalidManifest(msg) => write!(f, "invalid release manifest: {msg}"),
            Self::RevokedVersion(v) => write!(f, "release version {v} has been revoked upstream"),
            Self::SizeLimitExceeded { limit, actual } => {
                write!(
                    f,
                    "download exceeded {limit} byte cap (read {actual} bytes)"
                )
            }
            Self::MissingTarget(t) => write!(f, "release manifest has no binary for target '{t}'"),
            Self::ChecksumMismatch { expected, actual } => {
                write!(f, "sha256 mismatch: expected {expected}, got {actual}")
            }
        }
    }
}

impl std::error::Error for NetError {}

impl From<io::Error> for NetError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub type Result<T> = std::result::Result<T, NetError>;

pub struct NetClient {
    agent: ureq::Agent,
    release_base: String,
    github_token: Option<String>,
    user_agent: String,
}

impl NetClient {
    pub fn new(user_agent_version: &str) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_recv_body(Some(Duration::from_secs(300)))
            .max_redirects(5)
            .build();
        let release_base = resolve_release_base();
        let github_token = std::env::var("GITHUB_TOKEN")
            .or_else(|_| std::env::var("GH_TOKEN"))
            .ok()
            .filter(|s| !s.trim().is_empty());
        Self {
            agent: config.into(),
            release_base,
            github_token,
            user_agent: format!("bloodup/{user_agent_version}"),
        }
    }

    /// Reads raw binary bytes over HTTPS up to `max_bytes` (used for `.v2.sig` signatures).
    pub fn get_bytes(&self, url: &str, max_bytes: u64) -> Result<Vec<u8>> {
        ensure_https(url)?;
        let mut req = self.agent.get(url).header("User-Agent", &self.user_agent);
        if is_github_url(url)
            && let Some(token) = &self.github_token
        {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }
        let mut resp = req
            .call()
            .map_err(|e| NetError::Http(format!("{url}: {e}")))?;
        let mut reader = resp.body_mut().as_reader().take(max_bytes + 1);
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        if buf.len() as u64 > max_bytes {
            return Err(NetError::SizeLimitExceeded {
                limit: max_bytes,
                actual: buf.len() as u64,
            });
        }
        Ok(buf)
    }

    pub fn release_base(&self) -> &str {
        &self.release_base
    }

    pub fn get_text(&self, url: &str, max_bytes: u64) -> Result<String> {
        ensure_https(url)?;
        let mut req = self.agent.get(url).header("User-Agent", &self.user_agent);
        if is_github_url(url)
            && let Some(token) = &self.github_token
        {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }
        let mut resp = req
            .call()
            .map_err(|e| NetError::Http(format!("{url}: {e}")))?;
        let mut reader = resp.body_mut().as_reader().take(max_bytes + 1);
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        if buf.len() as u64 > max_bytes {
            return Err(NetError::SizeLimitExceeded {
                limit: max_bytes,
                actual: buf.len() as u64,
            });
        }
        String::from_utf8(buf).map_err(|e| NetError::InvalidManifest(e.to_string()))
    }

    pub fn get_checksums(&self, url: &str) -> Result<String> {
        self.get_text(url, MAX_CHECKSUM_FILE_BYTES)
    }

    /// Streams `url` to `dest_path`, computing SHA-256 on the fly and verifying
    /// against `expected_sha256` when provided. Returns lowercase hex SHA-256.
    pub fn download_verified(
        &self,
        url: &str,
        dest_path: &Path,
        expected_sha256: Option<&str>,
    ) -> Result<String> {
        ensure_https(url)?;
        let mut req = self.agent.get(url).header("User-Agent", &self.user_agent);
        if is_github_url(url)
            && let Some(token) = &self.github_token
        {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }
        let mut resp = req
            .call()
            .map_err(|e| NetError::Http(format!("{url}: {e}")))?;
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = File::create(dest_path)?;
        let mut reader = resp.body_mut().as_reader();
        let mut hasher = Sha256::new();
        let mut chunk = [0u8; 64 * 1024];
        let mut total: u64 = 0;

        loop {
            let n = reader.read(&mut chunk)?;
            if n == 0 {
                break;
            }
            total = total.saturating_add(n as u64);
            if total > MAX_DOWNLOAD_BYTES {
                drop(out);
                let _ = std::fs::remove_file(dest_path);
                return Err(NetError::SizeLimitExceeded {
                    limit: MAX_DOWNLOAD_BYTES,
                    actual: total,
                });
            }
            hasher.update(&chunk[..n]);
            out.write_all(&chunk[..n])?;
        }
        out.flush()?;
        let actual = to_lower_hex(&hasher.finalize());
        if let Some(expected) = expected_sha256 {
            let want = expected.to_ascii_lowercase();
            if actual != want {
                drop(out);
                let _ = std::fs::remove_file(dest_path);
                return Err(NetError::ChecksumMismatch {
                    expected: want,
                    actual,
                });
            }
        }
        Ok(actual)
    }
}

pub fn ensure_https(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(NetError::InsecureUrl(url.to_string()));
    }
    Ok(())
}

fn is_github_url(url: &str) -> bool {
    url.starts_with("https://api.github.com/") || url.starts_with("https://github.com/")
}

/// Resolves offline/enterprise mirror base URL in precedence order:
/// `BLOODUP_DIST_SERVER` -> `BLOODUP_MIRROR` -> `BLOOD_RELEASE_URL` -> `https://anoma.ly`.
pub fn resolve_release_base() -> String {
    for key in ["BLOODUP_DIST_SERVER", "BLOODUP_MIRROR", "BLOOD_RELEASE_URL"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    DEFAULT_RELEASE_BASE.to_string()
}
