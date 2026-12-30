use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use filetime::{FileTime, set_file_mtime};
use flate2::read::GzDecoder;
use tar::{Archive, EntryType};
use zip::ZipArchive;

use crate::proof_mtimes::{PROOF_MTIMES_ENTRY, is_proof_entry, parse_proof_mtimes};

/// Maximum archive size accepted (512 MiB).
pub const MAX_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug)]
pub enum ArchiveError {
    Io(io::Error),
    Zip(zip::result::ZipError),
    ArchiveTooLarge(u64),
    UnsupportedFormat(PathBuf),
    UnsafePath(String),
    UnsafeEntryType(String),
    InvalidProofMtimes(String),
    MissingSysrootSentinel(PathBuf),
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "archive I/O error: {e}"),
            Self::Zip(e) => write!(f, "zip error: {e}"),
            Self::ArchiveTooLarge(sz) => write!(f, "archive exceeds 512 MiB limit ({sz} bytes)"),
            Self::UnsupportedFormat(p) => write!(f, "unsupported archive format: {}", p.display()),
            Self::UnsafePath(p) => write!(f, "unsafe path in archive: {p}"),
            Self::UnsafeEntryType(msg) => write!(f, "disallowed archive entry type: {msg}"),
            Self::InvalidProofMtimes(msg) => write!(f, "invalid .blood-proof-mtimes: {msg}"),
            Self::MissingSysrootSentinel(p) => {
                write!(
                    f,
                    "missing or empty std-store/sysroot.k2 at {}",
                    p.display()
                )
            }
        }
    }
}

impl std::error::Error for ArchiveError {}

impl From<io::Error> for ArchiveError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<zip::result::ZipError> for ArchiveError {
    fn from(value: zip::result::ZipError) -> Self {
        Self::Zip(value)
    }
}

pub type Result<T> = std::result::Result<T, ArchiveError>;

#[derive(Debug, Clone)]
pub struct ExtractOptions {
    pub source_repo: String,
    pub archive_sha256: String,
    pub expect_sysroot: bool,
    pub is_windows_layout: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractReport {
    pub files_extracted: usize,
    pub proof_mtimes_restored: usize,
    pub dest_dir: PathBuf,
}

/// Validates and extracts a Blood toolchain archive into `dest_dir` via a
/// same-volume staging directory and atomic rename.
pub fn extract_toolchain(
    archive_path: &Path,
    dest_dir: &Path,
    opts: &ExtractOptions,
) -> Result<ExtractReport> {
    let meta = fs::metadata(archive_path)?;
    if meta.len() > MAX_ARCHIVE_BYTES {
        return Err(ArchiveError::ArchiveTooLarge(meta.len()));
    }

    let parent = dest_dir.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let stage = parent.join(format!(".stage-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&stage)?;

    let result = (|| {
        let lower = archive_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let (files_extracted, proof_mtimes_restored) = if lower.ends_with(".zip") {
            extract_zip_safe(archive_path, &stage)?
        } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
            (extract_tar_gz_safe(archive_path, &stage)?, 0)
        } else {
            return Err(ArchiveError::UnsupportedFormat(archive_path.to_path_buf()));
        };

        let content_root = collapse_single_top_dir(&stage)?;
        if opts.expect_sysroot {
            verify_sysroot_sentinel(&content_root, opts.is_windows_layout)?;
        }

        fs::write(
            content_root.join(".source-repo"),
            opts.source_repo.as_bytes(),
        )?;
        fs::write(
            content_root.join(".archive-sha256"),
            opts.archive_sha256.as_bytes(),
        )?;
        normalize_posix_perms(&content_root)?;

        if dest_dir.exists() {
            let backup = parent.join(format!(".old-{}-{nonce}", std::process::id()));
            fs::rename(dest_dir, &backup)?;
            if let Err(err) = fs::rename(&content_root, dest_dir) {
                let _ = fs::rename(&backup, dest_dir);
                return Err(ArchiveError::Io(err));
            }
            let _ = crate::tombstone::remove_or_tombstone(&backup);
        } else {
            fs::rename(&content_root, dest_dir)?;
        }

        Ok(ExtractReport {
            files_extracted,
            proof_mtimes_restored,
            dest_dir: dest_dir.to_path_buf(),
        })
    })();

    let _ = fs::remove_dir_all(&stage);
    result
}

/// Checks that `std-store/sysroot.k2` (or `share/blood/std-store/sysroot.k2` on Windows)
/// exists as a non-empty regular file (fixing `#641` and `#11881`).
pub fn verify_sysroot_sentinel(root: &Path, is_windows_layout: bool) -> Result<()> {
    let sentinel = if is_windows_layout {
        root.join("share")
            .join("blood")
            .join("std-store")
            .join("sysroot.k2")
    } else {
        root.join("std-store").join("sysroot.k2")
    };
    let meta = fs::symlink_metadata(&sentinel)
        .map_err(|_| ArchiveError::MissingSysrootSentinel(sentinel.clone()))?;
    if !meta.file_type().is_file() || meta.len() == 0 {
        return Err(ArchiveError::MissingSysrootSentinel(sentinel));
    }
    Ok(())
}

fn extract_tar_gz_safe(archive_path: &Path, dest: &Path) -> Result<usize> {
    // First pass: validate every entry before writing anything.
    {
        let file = File::open(archive_path)?;
        let gz = GzDecoder::new(file);
        let mut tar = Archive::new(gz);
        for entry in tar.entries()? {
            let entry = entry?;
            let path = entry.path()?.into_owned();
            validate_rel_path(&path)?;
            let kind = entry.header().entry_type();
            if !matches!(kind, EntryType::Regular | EntryType::Directory) {
                return Err(ArchiveError::UnsafeEntryType(format!(
                    "{} ({kind:?})",
                    path.display()
                )));
            }
        }
    }

    let file = File::open(archive_path)?;
    let gz = GzDecoder::new(file);
    let mut tar = Archive::new(gz);
    let mut count = 0usize;
    let mut deferred_mtimes: Vec<(PathBuf, FileTime)> = Vec::new();

    for entry in tar.entries()? {
        let mut entry = entry?;
        let rel = entry.path()?.into_owned();
        let target = dest.join(&rel);
        let mtime = entry
            .header()
            .mtime()
            .ok()
            .map(|s| FileTime::from_unix_time(s as i64, 0));
        match entry.header().entry_type() {
            EntryType::Directory => {
                fs::create_dir_all(&target)?;
            }
            EntryType::Regular => {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out = File::create(&target)?;
                io::copy(&mut entry, &mut out)?;
                count += 1;
                if let Some(ft) = mtime {
                    deferred_mtimes.push((target.clone(), ft));
                }
                apply_tar_mode(&entry, &target);
            }
            other => {
                return Err(ArchiveError::UnsafeEntryType(format!(
                    "{} ({other:?})",
                    rel.display()
                )));
            }
        }
    }
    for (path, ft) in deferred_mtimes {
        let _ = set_file_mtime(&path, ft);
    }
    Ok(count)
}

fn extract_zip_safe(archive_path: &Path, dest: &Path) -> Result<(usize, usize)> {
    let file = File::open(archive_path)?;
    let mut zip = ZipArchive::new(file)?;

    let mut proof_names: Vec<String> = Vec::new();
    let mut proof_sidecar_idx: Option<usize> = None;

    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let raw_name = entry.name().replace('\\', "/");
        if is_zip_symlink(entry.unix_mode()) {
            return Err(ArchiveError::UnsafeEntryType(format!(
                "{raw_name} (symlink)"
            )));
        }
        validate_rel_path(Path::new(&raw_name))?;
        if raw_name == PROOF_MTIMES_ENTRY {
            proof_sidecar_idx = Some(i);
            continue;
        }
        if is_proof_entry(&raw_name) {
            proof_names.push(raw_name);
        }
    }

    // Strict ASCII/ordinal sort matches `StringComparer.Ordinal` in `package-windows.ps1`.
    proof_names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));

    let proof_times = if let Some(idx) = proof_sidecar_idx {
        let mut entry = zip.by_index(idx)?;
        let mut raw = Vec::new();
        entry.read_to_end(&mut raw)?;
        Some(parse_proof_mtimes(&raw, proof_names.len())?)
    } else {
        None
    };

    let mut count = 0usize;
    for i in 0..zip.len() {
        if Some(i) == proof_sidecar_idx {
            continue;
        }
        let mut entry = zip.by_index(i)?;
        let norm_name = entry.name().replace('\\', "/");
        let out_path = dest.join(&norm_name);
        if entry.is_dir() || norm_name.ends_with('/') {
            fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = File::create(&out_path)?;
        io::copy(&mut entry, &mut out)?;
        count += 1;
    }

    let mut restored = 0usize;
    if let Some(times) = proof_times {
        for (name, ft) in proof_names.iter().zip(times.iter()) {
            let target = dest.join(name);
            set_file_mtime(&target, *ft)?;
            restored += 1;
        }
    }
    Ok((count, restored))
}

fn validate_rel_path(path: &Path) -> Result<()> {
    let raw = path.to_string_lossy();
    if raw.contains('\0') {
        return Err(ArchiveError::UnsafePath(raw.into_owned()));
    }
    // Reject Windows drive prefixes like `C:...` even when validating on POSIX.
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(ArchiveError::UnsafePath(raw.into_owned()));
    }
    for comp in path.components() {
        match comp {
            Component::CurDir | Component::Normal(_) => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ArchiveError::UnsafePath(raw.into_owned()));
            }
        }
    }
    Ok(())
}

fn is_zip_symlink(unix_mode: Option<u32>) -> bool {
    unix_mode.is_some_and(|m| (m & 0o170000) == 0o120000)
}

#[cfg(unix)]
fn apply_tar_mode<R: Read>(entry: &tar::Entry<'_, R>, target: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(mode) = entry.header().mode() {
        let safe = mode & 0o755;
        let _ = fs::set_permissions(target, fs::Permissions::from_mode(safe));
    }
}

#[cfg(not(unix))]
fn apply_tar_mode<R: Read>(_entry: &tar::Entry<'_, R>, _target: &Path) {}

#[cfg(unix)]
fn normalize_posix_perms(root: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        let mode = meta.permissions().mode() & !0o022;
        fs::set_permissions(&path, fs::Permissions::from_mode(mode))?;
        if meta.is_dir() {
            normalize_posix_perms(&path)?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn normalize_posix_perms(_root: &Path) -> Result<()> {
    Ok(())
}

fn collapse_single_top_dir(stage: &Path) -> Result<PathBuf> {
    let entries: Vec<_> = fs::read_dir(stage)?.filter_map(|e| e.ok()).collect();
    if entries.len() == 1 {
        let only = entries[0].path();
        if only.is_dir() && !only.join("bin").exists() && !only.join("std-store").exists() {
            return Ok(only);
        }
        // Standard tarball wraps everything in `blood-0.0.27-linux-x86_64/`
        if only.is_dir()
            && (only.join("blood").is_file() || only.join("bin").join("blood.exe").is_file())
        {
            return Ok(only);
        }
    }
    Ok(stage.to_path_buf())
}
