use std::fs;
use std::path::{Path, PathBuf};

use crate::version::BloodVersion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinSource {
    WorkspaceBlood(PathBuf),
    PackageBlood(PathBuf),
    DotBloodVersion(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolchainPin {
    pub version: BloodVersion,
    pub source: PinSource,
}

/// Walks upward from `start_dir` looking for:
/// 1. `workspace.blood` containing top-level `toolchain: "X.Y.Z"`
/// 2. `package.blood` containing top-level `toolchain: "X.Y.Z"`
/// 3. `.blood-version` containing `X.Y.Z`
pub fn find_toolchain_pin(start_dir: &Path) -> Option<ToolchainPin> {
    let mut dir = start_dir.to_path_buf();
    loop {
        let ws = dir.join("workspace.blood");
        if let Ok(text) = fs::read_to_string(&ws)
            && let Some(version) = parse_blood_toolchain_pin(&text)
        {
            return Some(ToolchainPin {
                version,
                source: PinSource::WorkspaceBlood(ws),
            });
        }
        let pkg = dir.join("package.blood");
        if let Ok(text) = fs::read_to_string(&pkg)
            && let Some(version) = parse_blood_toolchain_pin(&text)
        {
            return Some(ToolchainPin {
                version,
                source: PinSource::PackageBlood(pkg),
            });
        }
        let dot = dir.join(".blood-version");
        if let Ok(text) = fs::read_to_string(&dot)
            && let Some(first) = text
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#'))
            && let Ok(version) = BloodVersion::parse_str(first)
        {
            return Some(ToolchainPin {
                version,
                source: PinSource::DotBloodVersion(dot),
            });
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// Extracts `toolchain: "X.Y.Z"` at the root object depth (depth 1 inside
/// `Workspace { ... }` or `Package { ... }`), ignoring `//` comments and nested blocks.
pub fn parse_blood_toolchain_pin(text: &str) -> Option<BloodVersion> {
    let stripped = strip_line_comments(text);
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut escaped = false;
    let bytes = stripped.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                i += 1;
            }
            '{' => {
                depth += 1;
                i += 1;
            }
            '}' => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            't' if depth == 1 && is_ident_boundary(bytes, i) => {
                if let Some(ver) = try_parse_toolchain_field(&stripped[i..]) {
                    return Some(ver);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

fn is_ident_boundary(bytes: &[u8], idx: usize) -> bool {
    if idx == 0 {
        return true;
    }
    let prev = bytes[idx - 1];
    !(prev.is_ascii_alphanumeric() || prev == b'_')
}

fn try_parse_toolchain_field(slice: &str) -> Option<BloodVersion> {
    let rest = slice.strip_prefix("toolchain")?;
    if rest
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    let after_ws = rest.trim_start();
    let after_colon = after_ws.strip_prefix(':')?.trim_start();
    let after_quote = after_colon.strip_prefix('"')?;
    let end_quote = after_quote.find('"')?;
    let value = &after_quote[..end_quote];
    BloodVersion::parse_str(value).ok()
}

fn strip_line_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let mut in_string = false;
        let mut escaped = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if in_string {
                out.push(c);
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_string = false;
                }
            } else if c == '"' {
                in_string = true;
                out.push(c);
            } else if c == '/' && chars.peek() == Some(&'/') {
                break;
            } else {
                out.push(c);
            }
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_root_workspace_and_package_pin() {
        let ws = r#"
        Workspace {
            // toolchain: "0.0.1"
            members: ["pkg/*"]
            toolchain: "0.0.27"
            meta: Meta {
                toolchain: "0.0.99"
            }
        }
        "#;
        assert_eq!(parse_blood_toolchain_pin(ws).unwrap().to_string(), "0.0.27");
    }

    #[test]
    fn ignores_nested_and_commented_pins() {
        let pkg = r#"
        Package {
            name: "demo"
            // toolchain: "0.0.20"
            deps: [
                Dep { name: "foo", toolchain: "0.0.21" }
            ]
        }
        "#;
        assert!(parse_blood_toolchain_pin(pkg).is_none());
    }

    #[test]
    fn parses_dot_blood_version_walking_upward() {
        let base = std::env::temp_dir().join(format!("bloodup-pin-test-{}", std::process::id()));
        let nested = base.join("a").join("b");
        fs::create_dir_all(&nested).unwrap();
        fs::write(base.join(".blood-version"), "# pinned\n0.0.26\n").unwrap();
        let pin = find_toolchain_pin(&nested).unwrap();
        assert_eq!(pin.version.to_string(), "0.0.26");
        let _ = fs::remove_dir_all(&base);
    }
}
