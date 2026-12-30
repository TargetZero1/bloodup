use filetime::FileTime;

use crate::extract::{ArchiveError, Result};

/// Name of the Windows ZIP timestamp sidecar emitted by `package-windows.ps1`.
pub const PROOF_MTIMES_ENTRY: &str = ".blood-proof-mtimes";

/// Difference between .NET epoch (`0001-01-01T00:00:00Z`) and Unix epoch (`1970-01-01T00:00:00Z`)
/// in 100-nanosecond ticks.
pub const DOTNET_TO_UNIX_TICKS: i64 = 621_355_968_000_000_000;

/// Difference between .NET epoch and Windows FILETIME epoch (`1601-01-01T00:00:00Z`)
/// in 100-nanosecond ticks.
pub const DOTNET_TO_FILETIME_TICKS: i64 = 504_911_232_000_000_000;

/// Returns true if an archive entry path matches
/// `^share/blood/std-store/k2-std/[0-9a-fA-F]+/proofs/` (a non-directory proof file).
pub fn is_proof_entry(normalized_name: &str) -> bool {
    if normalized_name.ends_with('/') {
        return false;
    }
    let Some(rest) = normalized_name.strip_prefix("share/blood/std-store/k2-std/") else {
        return false;
    };
    let Some((hash, tail)) = rest.split_once('/') else {
        return false;
    };
    if hash.is_empty() || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let Some(proof_file) = tail.strip_prefix("proofs/") else {
        return false;
    };
    !proof_file.is_empty()
}

/// Parses raw little-endian 8-byte `i64` .NET `DateTime.Ticks` values and validates
/// exact correspondence with `expected_count` sorted proof entries.
pub fn parse_proof_mtimes(raw: &[u8], expected_count: usize) -> Result<Vec<FileTime>> {
    if !raw.len().is_multiple_of(8) {
        return Err(ArchiveError::InvalidProofMtimes(format!(
            "byte length {} is not a multiple of 8",
            raw.len()
        )));
    }
    let entry_count = raw.len() / 8;
    if entry_count != expected_count {
        return Err(ArchiveError::InvalidProofMtimes(format!(
            "expected {expected_count} timestamps, found {entry_count}"
        )));
    }
    let mut times = Vec::with_capacity(entry_count);
    for chunk in raw.chunks_exact(8) {
        let ticks = i64::from_le_bytes(chunk.try_into().expect("8-byte chunk"));
        times.push(dotnet_ticks_to_filetime(ticks)?);
    }
    Ok(times)
}

/// Converts 100-ns .NET `DateTime.Ticks` (UTC) to `filetime::FileTime`.
pub fn dotnet_ticks_to_filetime(dotnet_ticks: i64) -> Result<FileTime> {
    if dotnet_ticks < 0 {
        return Err(ArchiveError::InvalidProofMtimes(format!(
            "negative .NET ticks value: {dotnet_ticks}"
        )));
    }
    let unix_ticks = dotnet_ticks - DOTNET_TO_UNIX_TICKS;
    let secs = unix_ticks.div_euclid(10_000_000);
    let rem_ticks = unix_ticks.rem_euclid(10_000_000) as u32;
    Ok(FileTime::from_unix_time(secs, rem_ticks * 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_valid_proof_file_paths() {
        assert!(is_proof_entry(
            "share/blood/std-store/k2-std/deadBEEF01/proofs/a.k2p"
        ));
        assert!(is_proof_entry(
            "share/blood/std-store/k2-std/0/proofs/sub/b.k2p"
        ));
        assert!(!is_proof_entry(
            "share/blood/std-store/k2-std/deadbeef/proofs/"
        ));
        assert!(!is_proof_entry(
            "share/blood/std-store/k2-std/nothex/proofs/a.k2p"
        ));
        assert!(!is_proof_entry("share/blood/std-store/sysroot.k2"));
    }

    #[test]
    fn converts_dotnet_ticks_with_100ns_precision() {
        // 2026-12-30T00:00:00.1234567Z
        let unix_secs: i64 = 1_798_588_800;
        let subsec_ticks: i64 = 1_234_567;
        let dotnet_ticks = DOTNET_TO_UNIX_TICKS + unix_secs * 10_000_000 + subsec_ticks;
        let ft = dotnet_ticks_to_filetime(dotnet_ticks).unwrap();
        assert_eq!(ft.unix_seconds(), unix_secs);
        assert_eq!(ft.nanoseconds(), 123_456_700);
    }

    #[test]
    fn rejects_wrong_length_or_count() {
        assert!(parse_proof_mtimes(&[0u8; 7], 1).is_err());
        assert!(parse_proof_mtimes(&[0u8; 16], 1).is_err());
        assert!(parse_proof_mtimes(&[], 0).unwrap().is_empty());
    }
}
