use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::error::{CoreError, Result};

/// Maximum checksum file size accepted (1 MiB).
pub const MAX_CHECKSUM_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksumEntry {
    pub sha256: String,
    pub filename: String,
}

#[derive(Debug, Clone, Default)]
pub struct ChecksumList {
    entries: BTreeMap<String, String>,
}

impl ChecksumList {
    /// Parses GNU `sha256sum` output fail-closed:
    /// requires 64 lowercase/uppercase hex digits followed by `"  "` or `" *"`.
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() as u64 > MAX_CHECKSUM_FILE_BYTES {
            return Err(CoreError::InvalidChecksum(
                "file exceeds 1 MiB limit".into(),
            ));
        }
        let mut entries = BTreeMap::new();
        for (idx, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            if line.len() < 67 {
                return Err(CoreError::InvalidChecksum(format!(
                    "line {} is too short",
                    idx + 1
                )));
            }
            let (hash, rest) = line.split_at(64);
            if !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(CoreError::InvalidChecksum(format!(
                    "line {} has invalid sha256 hex digest",
                    idx + 1
                )));
            }
            let filename = rest
                .strip_prefix("  ")
                .or_else(|| rest.strip_prefix(" *"))
                .ok_or_else(|| {
                    CoreError::InvalidChecksum(format!(
                        "line {} must separate hash and filename with two spaces or ' *'",
                        idx + 1
                    ))
                })?;
            let filename = filename.trim();
            if filename.is_empty() || filename.contains('\0') {
                return Err(CoreError::InvalidChecksum(format!(
                    "line {} has empty or invalid filename",
                    idx + 1
                )));
            }
            let normalized = hash.to_ascii_lowercase();
            let base = filename.strip_prefix("./").unwrap_or(filename).to_string();
            if let Some(prev) = entries.insert(base.clone(), normalized.clone())
                && prev != normalized
            {
                return Err(CoreError::InvalidChecksum(format!(
                    "conflicting checksum entries for {base}"
                )));
            }
        }
        if entries.is_empty() {
            return Err(CoreError::InvalidChecksum(
                "no checksum entries found".into(),
            ));
        }
        Ok(Self { entries })
    }

    pub fn lookup(&self, filename: &str) -> Result<&str> {
        let base = filename.strip_prefix("./").unwrap_or(filename);
        self.entries
            .get(base)
            .map(String::as_str)
            .ok_or_else(|| CoreError::MissingChecksum(base.to_string()))
    }

    pub fn verify_bytes(&self, filename: &str, actual_hex: &str) -> Result<()> {
        let expected = self.lookup(filename)?;
        let actual = actual_hex.to_ascii_lowercase();
        if expected != actual {
            return Err(CoreError::ChecksumMismatch {
                file: filename.to_string(),
                expected: expected.to_string(),
                actual,
            });
        }
        Ok(())
    }

    pub fn entries(&self) -> impl Iterator<Item = ChecksumEntry> + '_ {
        self.entries.iter().map(|(f, h)| ChecksumEntry {
            sha256: h.clone(),
            filename: f.clone(),
        })
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    to_lower_hex(&digest)
}

pub fn to_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_HASH: &str = "a3f1000000000000000000000000000000000000000000000000000000000001";
    const OTHER_HASH: &str = "b3f1000000000000000000000000000000000000000000000000000000000002";

    #[test]
    fn parses_two_space_and_binary_star_formats() {
        let text = format!(
            "{SAMPLE_HASH}  blood-0.0.27-windows-x86_64.zip\n{OTHER_HASH} *./thorn-linux-x64.tar.gz\r\n"
        );
        let list = ChecksumList::parse(&text).unwrap();
        assert_eq!(
            list.lookup("blood-0.0.27-windows-x86_64.zip").unwrap(),
            SAMPLE_HASH
        );
        assert_eq!(list.lookup("thorn-linux-x64.tar.gz").unwrap(), OTHER_HASH);
    }

    #[test]
    fn rejects_conflicting_duplicate_entries() {
        let text = format!("{SAMPLE_HASH}  file.zip\n{OTHER_HASH}  file.zip\n");
        assert!(ChecksumList::parse(&text).is_err());
    }

    #[test]
    fn rejects_malformed_separator_and_bad_hex() {
        assert!(ChecksumList::parse(&format!("{SAMPLE_HASH} file.zip\n")).is_err());
        let bad = "z".repeat(64);
        assert!(ChecksumList::parse(&format!("{bad}  file.zip\n")).is_err());
        assert!(ChecksumList::parse("").is_err());
    }

    #[test]
    fn verifies_matching_and_rejects_mismatch() {
        let list = ChecksumList::parse(&format!("{SAMPLE_HASH}  a.zip\n")).unwrap();
        assert!(
            list.verify_bytes("a.zip", &SAMPLE_HASH.to_ascii_uppercase())
                .is_ok()
        );
        assert!(list.verify_bytes("a.zip", OTHER_HASH).is_err());
    }
}
