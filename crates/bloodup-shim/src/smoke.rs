use std::fs;
use std::path::Path;
use std::process::Command;

use bloodup_core::BloodVersion;

/// Runs `blood --version` in a sanitized environment matching `install.sh`
/// and verifies the output begins with `"blood <version>"`.
pub fn smoke_test_blood(
    blood_bin: &Path,
    expected_version: BloodVersion,
) -> Result<String, String> {
    if !blood_bin.is_file() {
        return Err(format!("blood binary missing at {}", blood_bin.display()));
    }
    let cwd = std::env::temp_dir().join(format!("bloodup-smoke-{}", std::process::id()));
    let _ = fs::create_dir_all(&cwd);

    let mut cmd = Command::new(blood_bin);
    cmd.arg("--version")
        .current_dir(&cwd)
        .env("BLOOD_TOOLCHAIN", "local")
        .env("BLOOD_TOOLCHAIN_AUTO", "0")
        .env("BLOOD_CALLS", "off");

    let output = cmd
        .output()
        .map_err(|e| format!("failed to run {}: {e}", blood_bin.display()));
    let _ = fs::remove_dir_all(&cwd);
    let output = output?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "blood --version exited with {}: {}",
            output.status,
            stderr.trim()
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next().unwrap_or("").trim().to_string();
    let expected_prefix = format!("blood {expected_version}");
    if !first_line.starts_with(&expected_prefix) {
        return Err(format!(
            "unexpected version output '{first_line}' (expected prefix '{expected_prefix}')"
        ));
    }
    Ok(first_line)
}
