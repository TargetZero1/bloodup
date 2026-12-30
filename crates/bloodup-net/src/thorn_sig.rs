use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use bloodup_core::Target;

use crate::client::{NetError, Result};

/// Pinned Ed25519 public key from `anomalyco/thorn/.github/release/sign.sh` (32 bytes raw hex).
pub const THORN_RELEASE_PUBKEY_HEX: &str =
    "283b72400871191a76edd2680d03ce48df5969ae4259ab4494481694532f9441";

/// Formats the exact v2 signed payload verified by `thorn`:
/// `anomaly.thorn.<channel>.<os>-artifact.v2\n<version>\n<sha256>\n`
pub fn build_thorn_v2_message(
    channel: &str,
    target: Target,
    version: &str,
    sha256_hex: &str,
) -> Result<Vec<u8>> {
    let os = match target {
        Target::LinuxX64 | Target::LinuxX64Baseline | Target::LinuxArm64 => "linux",
        Target::MacosArm64 => "macos",
        Target::WindowsX64 => "windows",
    };
    let clean_ver = version.trim().trim_start_matches('v');
    let clean_sha = sha256_hex.trim().to_ascii_lowercase();
    if clean_sha.len() != 64 || !clean_sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(NetError::InvalidManifest(format!(
            "invalid sha256 digest for thorn signature verification: {sha256_hex}"
        )));
    }
    Ok(
        format!("anomaly.thorn.{channel}.{os}-artifact.v2\n{clean_ver}\n{clean_sha}\n")
            .into_bytes(),
    )
}

/// Returns the GitHub Releases `.v2.sig` URL for a raw `thorn` artifact.
pub fn thorn_v2_sig_url(version: &str, target: Target) -> String {
    let clean_ver = version.trim().trim_start_matches('v');
    let asset = match target {
        Target::WindowsX64 => "thorn-windows-x64.exe",
        Target::LinuxX64 | Target::LinuxX64Baseline => "thorn-linux-x64",
        Target::LinuxArm64 => "thorn-linux-arm64",
        Target::MacosArm64 => "thorn-macos-arm64",
    };
    format!("https://github.com/anomalyco/thorn/releases/download/v{clean_ver}/{asset}.v2.sig")
}

/// Verifies a raw 64-byte Ed25519 `.v2.sig` against the pinned Thorn release public key.
pub fn verify_thorn_v2_signature(
    channel: &str,
    target: Target,
    version: &str,
    sha256_hex: &str,
    sig_bytes: &[u8],
) -> Result<()> {
    let pubkey = decode_hex_32(THORN_RELEASE_PUBKEY_HEX)?;
    verify_thorn_v2_with_key(&pubkey, channel, target, version, sha256_hex, sig_bytes)
}

pub fn verify_thorn_v2_with_key(
    pubkey: &[u8; 32],
    channel: &str,
    target: Target,
    version: &str,
    sha256_hex: &str,
    sig_bytes: &[u8],
) -> Result<()> {
    if sig_bytes.len() != 64 {
        return Err(NetError::InvalidManifest(format!(
            "invalid thorn Ed25519 signature length: expected 64 bytes, got {}",
            sig_bytes.len()
        )));
    }
    let message = build_thorn_v2_message(channel, target, version, sha256_hex)?;
    UnparsedPublicKey::new(&ED25519, pubkey)
        .verify(&message, sig_bytes)
        .map_err(|_| {
            NetError::InvalidManifest(format!(
                "thorn Ed25519 signature verification failed for {version} ({target})"
            ))
        })
}

fn decode_hex_32(hex: &str) -> Result<[u8; 32]> {
    if hex.len() != 64 {
        return Err(NetError::InvalidManifest(
            "pinned pubkey must be 64 hex chars".into(),
        ));
    }
    let mut out = [0u8; 32];
    let bytes = hex.as_bytes();
    for i in 0..32 {
        let hi = hex_nibble(bytes[i * 2])?;
        let lo = hex_nibble(bytes[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(NetError::InvalidManifest(
            "invalid hex char in pubkey".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};

    #[test]
    fn builds_exact_v2_signed_message_and_url() {
        let sha = "a".repeat(64);
        let msg = build_thorn_v2_message("stable", Target::WindowsX64, "v0.3.17", &sha).unwrap();
        assert_eq!(
            String::from_utf8(msg).unwrap(),
            format!("anomaly.thorn.stable.windows-artifact.v2\n0.3.17\n{sha}\n")
        );
        assert_eq!(
            thorn_v2_sig_url("0.3.17", Target::WindowsX64),
            "https://github.com/anomalyco/thorn/releases/download/v0.3.17/thorn-windows-x64.exe.v2.sig"
        );
    }

    #[test]
    fn verifies_valid_ed25519_sig_and_rejects_tampering() {
        let seed = [7u8; 32];
        let kp = Ed25519KeyPair::from_seed_unchecked(&seed).unwrap();
        let pub_bytes: [u8; 32] = kp.public_key().as_ref().try_into().unwrap();
        let sha = "b".repeat(64);
        let msg = build_thorn_v2_message("stable", Target::LinuxX64, "0.3.17", &sha).unwrap();
        let sig = kp.sign(&msg);

        assert!(
            verify_thorn_v2_with_key(
                &pub_bytes,
                "stable",
                Target::LinuxX64,
                "0.3.17",
                &sha,
                sig.as_ref()
            )
            .is_ok()
        );
        // Tampered version must fail.
        assert!(
            verify_thorn_v2_with_key(
                &pub_bytes,
                "stable",
                Target::LinuxX64,
                "0.3.18",
                &sha,
                sig.as_ref()
            )
            .is_err()
        );
        // Tampered signature length must fail.
        assert!(
            verify_thorn_v2_with_key(
                &pub_bytes,
                "stable",
                Target::LinuxX64,
                "0.3.17",
                &sha,
                &[0u8; 32]
            )
            .is_err()
        );
        // Wrong pinned key must fail.
        assert!(
            verify_thorn_v2_signature("stable", Target::LinuxX64, "0.3.17", &sha, sig.as_ref())
                .is_err()
        );
    }
}
