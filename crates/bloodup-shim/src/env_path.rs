use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathUpdateResult {
    AlreadyPresent,
    Added,
    ManualHint(String),
}

/// On Windows, safely appends `bin_dir` to `HKCU\Environment\Path` preserving
/// `REG_EXPAND_SZ` tokens (`%VAR%`). On POSIX, returns a copy-pasteable shell hint.
pub fn ensure_dir_in_user_path(bin_dir: &Path) -> Result<PathUpdateResult, String> {
    #[cfg(windows)]
    {
        add_to_windows_user_path(bin_dir)
    }
    #[cfg(not(windows))]
    {
        Ok(PathUpdateResult::ManualHint(format!(
            "export PATH=\"{}:$PATH\"",
            bin_dir.display()
        )))
    }
}

#[cfg(windows)]
fn add_to_windows_user_path(bin_dir: &Path) -> Result<PathUpdateResult, String> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, RegType};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let env_key = hkcu
        .open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
        .map_err(|e| format!("failed to open HKCU\\Environment: {e}"))?;

    let target = bin_dir.to_string_lossy().to_string();
    let target_norm = target.trim_end_matches('\\').to_ascii_lowercase();

    let current = match env_key.get_raw_value("Path") {
        Ok(raw) => String::from_utf8_lossy(
            &raw.bytes
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .flat_map(|u| {
                    char::from_u32(u as u32).map(|ch| {
                        let mut b = [0u8; 4];
                        ch.encode_utf8(&mut b).as_bytes().to_vec()
                    })
                })
                .flatten()
                .collect::<Vec<u8>>(),
        )
        .trim_end_matches('\0')
        .to_string(),
        Err(_) => String::new(),
    };

    let already = current
        .split(';')
        .any(|entry| entry.trim().trim_end_matches('\\').to_ascii_lowercase() == target_norm);
    if already {
        return Ok(PathUpdateResult::AlreadyPresent);
    }

    let updated = if current.trim().is_empty() {
        target
    } else {
        format!("{};{target}", current.trim_end_matches(';'))
    };

    let mut utf16_bytes = Vec::with_capacity((updated.len() + 1) * 2);
    for code_unit in updated.encode_utf16().chain(std::iter::once(0u16)) {
        utf16_bytes.extend_from_slice(&code_unit.to_le_bytes());
    }
    let reg_val = winreg::RegValue {
        bytes: utf16_bytes,
        vtype: RegType::REG_EXPAND_SZ,
    };
    env_key
        .set_raw_value("Path", &reg_val)
        .map_err(|e| format!("failed to update HKCU\\Environment\\Path: {e}"))?;
    Ok(PathUpdateResult::Added)
}
