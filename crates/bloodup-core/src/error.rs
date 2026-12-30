use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum CoreError {
    InvalidVersion(String),
    UnsupportedTarget(String),
    InvalidChecksum(String),
    ChecksumMismatch {
        file: String,
        expected: String,
        actual: String,
    },
    MissingChecksum(String),
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    MissingHomeDir,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVersion(v) => write!(f, "invalid Blood version '{v}' (expected X.Y.Z)"),
            Self::UnsupportedTarget(t) => write!(f, "unsupported platform target: {t}"),
            Self::InvalidChecksum(msg) => write!(f, "invalid checksum file: {msg}"),
            Self::ChecksumMismatch {
                file,
                expected,
                actual,
            } => write!(
                f,
                "sha256 mismatch for {file}: expected {expected}, got {actual}"
            ),
            Self::MissingChecksum(file) => write!(f, "missing sha256 entry for {file}"),
            Self::Io { path, source } => write!(f, "I/O error at {}: {source}", path.display()),
            Self::MissingHomeDir => {
                write!(f, "could not determine home or local app data directory")
            }
        }
    }
}

impl std::error::Error for CoreError {}

pub type Result<T> = std::result::Result<T, CoreError>;
