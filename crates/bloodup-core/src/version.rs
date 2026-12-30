use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};

/// Strict semver version (`X.Y.Z` without leading zeros or `v` prefix).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BloodVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl BloodVersion {
    pub fn parse_str(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        let stripped = trimmed.strip_prefix('v').unwrap_or(trimmed);
        let mut parts = stripped.split('.');
        let (Some(maj), Some(min), Some(pat), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(CoreError::InvalidVersion(raw.to_string()));
        };
        Ok(Self {
            major: parse_component(maj, raw)?,
            minor: parse_component(min, raw)?,
            patch: parse_component(pat, raw)?,
        })
    }

    pub fn tag(&self) -> String {
        format!("v{self}")
    }

    pub fn dir_name(&self) -> String {
        format!("v{self}")
    }
}

fn parse_component(part: &str, full: &str) -> Result<u64> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(CoreError::InvalidVersion(full.to_string()));
    }
    if part.len() > 1 && part.starts_with('0') {
        return Err(CoreError::InvalidVersion(full.to_string()));
    }
    part.parse::<u64>()
        .map_err(|_| CoreError::InvalidVersion(full.to_string()))
}

impl Ord for BloodVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

impl PartialOrd for BloodVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for BloodVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for BloodVersion {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_versions_with_or_without_v() {
        let a = BloodVersion::parse_str("0.0.27").unwrap();
        let b = BloodVersion::parse_str("v0.0.27").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_string(), "0.0.27");
        assert_eq!(a.tag(), "v0.0.27");
    }

    #[test]
    fn rejects_leading_zeros_and_malformed_strings() {
        for bad in [
            "",
            "0.0",
            "0.0.27.1",
            "01.0.0",
            "0.00.1",
            "0.0.27-rc1",
            "abc",
        ] {
            assert!(
                BloodVersion::parse_str(bad).is_err(),
                "expected error for {bad}"
            );
        }
    }

    #[test]
    fn orders_versions_numerically() {
        let v9 = BloodVersion::parse_str("0.0.9").unwrap();
        let v10 = BloodVersion::parse_str("0.0.10").unwrap();
        let v1_0 = BloodVersion::parse_str("0.1.0").unwrap();
        assert!(v9 < v10);
        assert!(v10 < v1_0);
    }
}
