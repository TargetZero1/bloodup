# ADR 001: BloodUp Architecture and Windows Layout

- Status: Accepted
- Date: 2026-12-30

## Context

`anomalyco/blood` (`v0.0.27`) ships prebuilt compiler archives for `linux-x86_64`, `linux-arm64`, `macos-arm64`, and `windows-x86_64`, plus `thorn` and 11 first-party CLI tools via `anoma.ly/release`. Several gaps block everyday Windows and CI usage:

1. `blood toolchain install`, `blood toolchain default`, and `blood update` fail on Windows.
2. `install.ps1` installs a single version to `%LOCALAPPDATA%\Programs\Blood`, while Blood's own pre-load dispatcher (`dispatch.blood`) looks for multi-version slots in `%LOCALAPPDATA%\Blood\toolchains\v<ver>\bin\blood.exe`.
3. Windows ZIP archives only store 2-second DOS timestamps. `package-windows.ps1` records exact 100-ns .NET `DateTime.Ticks` in `.blood-proof-mtimes` at archive root; naive unzipping invalidates the K2 proof cache.
4. Upstream `setup-blood` rejects Windows and `linux-arm64` (`#3297`) and caches `pkgs/` instead of `v1/pkgs/` (`#12527`).
5. No unified installer/updater exists for the Blood compiler + `thorn` + first-party CLI suite (`#8454`).

## Decisions

### 1. Rust Single Static Binary with `ureq` + `rustls` (No `tokio`)
- Workspace-wide `unsafe_code = "forbid"`, Rust 2024 edition.
- Use synchronous `ureq` + `rustls` instead of `reqwest` + `tokio` to keep the stripped static binary compact (target under 4 MB) and cold-start under a few milliseconds for shim dispatch.
- Use `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`, and `overflow-checks = true`.

### 2. Hardlinked `argv[0]` Proxy Shims (No Windows Symlinks)
- NTFS symlinks require Administrator or Developer Mode on Windows; hardlinks work in user space.
- Place `bloodup(.exe)` in `<root>/bin/` and create proxy entries (`blood`, `bdev`, `blood-dev`, `thorn`, CLI tools) via hardlink, falling back to symlink (POSIX) or copy.
- When invoked as a proxy, resolve the target toolchain (`BLOOD_TOOLCHAIN` -> `workspace.blood`/`package.blood` -> `.blood-version` -> `settings.toml` -> latest installed) and forward execution.

### 3. Align With Blood's Native Multi-Version Layout
- POSIX root: `$HOME/.blood` with `toolchains/v<ver>/blood`, cache at `$XDG_CACHE_HOME/blood/v1/pkgs` (else `$HOME/.cache/blood/v1/pkgs`).
- Windows root: `%LOCALAPPDATA%\Blood` with `toolchains\v<ver>\bin\blood.exe` and `share\blood\std-store\sysroot.k2`, cache at `%LOCALAPPDATA%\blood\cache\v1\pkgs`.
- Warn explicitly in `doctor` when `BLOOD_HOME` diverges from the hardcoded root used by `dispatch.blood` (`#3492`).

### 4. Fail-Closed Archive Extraction and `.blood-proof-mtimes`
- Verify `SHA256SUMS` before staging; reject archives > 512 MiB and checksum files > 1 MiB.
- Reject path traversal, absolute paths, drive letters, symlinks, hardlinks, FIFOs, and device nodes before writing to disk.
- Decode `.blood-proof-mtimes` (raw little-endian `i64` .NET ticks for sorted `share/blood/std-store/k2-std/<hex>/proofs/` entries), validate `bytes.len() == 8 * count`, omit `.blood-proof-mtimes` from disk, and apply exact 100-ns UTC mtimes via `filetime`.
- Clear `0022` group/other write bits on POSIX so Blood accepts the extracted cache/toolchain.
- Stage on the same volume, smoke-test `blood --version` with a sanitized environment, then atomically rename into place.

### 5. Dual Release Source
- Primary metadata endpoint: `https://anoma.ly/release/<app>/cli/stable.json` (schema v1, rejects `revoked_versions`, avoids GitHub API rate limits).
- Fallback and historical version endpoint: `https://github.com/anomalyco/blood/releases/download/v<ver>/...` with `SHA256SUMS.txt` (or `SHA256SUMS` for `thorn`).

### 6. Monorepo Root `action.yml` (`node24`, Planned for `v0.2.0`)
- Keeping `action.yml` at repo root gives one brand and star pool (`uses: TargetZero1/bloodup@v1`) without committing Rust binaries to git.
- The `node24` Action bundles TypeScript via `esbuild` to `dist/main.cjs` and `dist/post.cjs`, uses `@actions/tool-cache` and `@actions/cache` with `post-if: success()`, and fixes `#3297`, `#12527`, and `#641`.

## Consequences
- Users on Windows get multi-version Blood management that works seamlessly with Blood's own dispatcher.
- Release builds are built locally and published via `gh release create` (no automatic push/PR GitHub Actions workflows while repository billing is locked).
