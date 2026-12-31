# BloodUp Launch Kit

Plain, honest drafts for Show HN, `r/rust`, `r/opencode`, and the `anomalyco/blood#8454` update. Review and swap version tags after publishing `v1.0.0`.

## Pre-launch checklist

- Confirm `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and `cargo test --locked --workspace` pass.
- Confirm `npm --prefix action run typecheck && npm --prefix action run build && npm --prefix action test` pass.
- Confirm latest GitHub Release includes `bloodup.exe`, `bloodup-v0.4.0-x86_64-pc-windows-msvc.zip`, and `SHA256SUMS.txt`.
- Confirm release binary has 0 ASCII and 0 UTF-16 local path hits.
- Confirm Scoop (`bucket/bloodup.json`) and Winget (`packaging/winget/TargetZero1.BloodUp/`) hashes match `SHA256SUMS.txt`.

---

## Show HN

**Title:**
`Show HN: BloodUp - 2.19 MB Rust toolchain manager, doctor, and CI Action for Blood`

**Comment:**
Hi HN, I built **BloodUp** to make installing, pinning, switching, and diagnosing the Blood programming language (`anomalyco/blood`) practical on Windows, Linux, and macOS.

Upstream `blood toolchain install` and `blood update` only run on POSIX right now, Windows `install.ps1` overwrites a single folder instead of matching the multi-version path Blood's dispatcher expects (`%LOCALAPPDATA%\Blood\toolchains\v<ver>`), and naive ZIP extraction breaks Blood's K2 proof cache because ZIP only stores 2-second DOS timestamps.

What BloodUp (`v0.4.0`) ships:
- Compact pure-Rust static binary (`2.19 MB`, Rust 2024, `unsafe_code = "forbid"`, sync `ureq` + `rustls`, no `tokio`).
- Multi-version installs aligned with Blood's native dispatcher, using NTFS/POSIX hardlink proxy shims instead of symlinks (no Windows Developer Mode or admin needed).
- Full `.blood-proof-mtimes` binary decoder restoring exact 100-ns UTC .NET `DateTime.Ticks` timestamps on extracted proof files.
- Dual release sources: `anoma.ly/release/<app>/cli/stable.json` (checks `revoked_versions`) plus GitHub Releases fallback with fail-closed `SHA256SUMS.txt` checks and offline mirror overrides (`BLOODUP_DIST_SERVER`, `BLOODUP_MIRROR`).
- Unified installer for `thorn` (with pinned Ed25519 `.v2.sig` verification via `aws-lc-rs`) and all 11 first-party Blood CLI tools.
- `bloodup doctor` (`--json` + fix hints) checking AVX2 (`#4092`), Clang, `lld-link`/`wasm-ld`, MSVC Build Tools, ambient Windows `INCLUDE` (`#7991`), `LongPathsEnabled` (`#2108`), `BLOOD_HOME` drift (`#3492`), PATH shadowing, `std-store/sysroot.k2` (`#11881`), and `v1/pkgs` cache health.
- Root `action.yml` (`node24` TypeScript Action) covering all 4 published Blood targets (`#3297`), real `v1/pkgs` caching (`#12527`), restored cache validation (`#641`), Windows proof mtimes, optional `objs/`/`BLOOD_DB` caching (`#8962`), and inline PR diagnostics.

Measured end-to-end on Windows x64 (`v0.4.0`, median of 3 runs via `docs/bench.ps1`):
- `bloodup completions powershell`: 12.8 ms
- `bloodup tools list --json`: 13.6 ms
- `bloodup --version`: 13.9 ms
- `bloodup cache status --json`: 14.9 ms
- `bloodup install` (50-proof synthetic ZIP + SHA-256 + 100-ns proof mtimes): 79.1 ms
- `bloodup doctor --json`: 168.7 ms

Current limitations:
- Prebuilt release binaries currently cover Windows x64; macOS and Linux build from source via Cargo or Homebrew formula.
- Upstream Blood only publishes prebuilt compiler archives for `linux-x86_64`, `linux-arm64`, `macos-arm64`, and `windows-x86_64`.

Repo: https://github.com/TargetZero1/bloodup

---

## `r/rust`

**Title:**
`BloodUp: a 2.19 MB pure-Rust toolchain manager, Ed25519 verifier, and doctor for the Blood language`

**Body:**
Sharing **BloodUp** (`v0.4.0`), a 6-crate Rust 2024 workspace (`unsafe_code = "forbid"` throughout) that manages Blood compiler toolchains, `thorn`, and the 11 first-party Blood CLI tools.

Highlights from the Rust side:
- Kept the stripped release binary at `2.19 MB` by using sync `ureq` + `rustls` instead of `reqwest` + `tokio`, `opt-level = "z"`, fat LTO, `panic = "abort"`, and minimal `clap` features.
- Reused `aws-lc-rs` (already pulled in by `rustls`) to verify `thorn`'s raw 64-byte Ed25519 `.v2.sig` signatures against the pinned upstream key (`+~15 KB` binary delta).
- Implemented fail-closed archive extraction rejecting path traversal, drive prefixes, symlinks, hardlinks, FIFOs, and device nodes, plus a Windows `.blood-proof-mtimes` 100-ns .NET ticks decoder and tombstone reaper for locked `std-store` files.
- Hardlink-first `argv[0]` proxy shims avoid Windows symlink permission failures.
- Remapped both Rust paths (`--remap-path-prefix`) and MSVC C `__FILE__` paths (`/d1trimfile` in `_CL_`) so release builds leak zero local usernames.

Repo and reproducible benchmarks (`docs/bench.ps1`): https://github.com/TargetZero1/bloodup

---

## `r/opencode` (AutoMod-safe: attach `docs/social.png`, avoid raw repo URLs)

**Title:**
`BloodUp v0.4.0 is out: Scoop/Winget manifests, benchmarks, node24 GitHub Action, and thorn Ed25519 checks`

**Comment:**
Quick update on BloodUp (on GitHub under `TargetZero1/bloodup`): since `v0.1.0` I shipped the standalone GitHub Action (`v0.2.0`), pinned Ed25519 `.v2.sig` verification for `thorn` plus `UPGRADE.md` / `api-diff.txt` digests and `SKILL.md` sync (`v0.3.0`), and now Scoop, Winget, Homebrew, `cargo-binstall`, and reproducible benchmarks (`v0.4.0`).

Startup and catalog commands sit around 13 to 15 ms, a full Windows `doctor --json` check takes about 169 ms, and offline extracting a 50-proof ZIP with SHA-256 verification and 100-ns `.blood-proof-mtimes` restoration finishes in about 79 ms.

Next milestone is lockstep `v1.0.0` (with floating `@v1` Action tag), then shifting main focus to `TargetZero1/pyblood`.

---

## `anomalyco/blood#8454` Follow-up (optional, once `v1.0.0` ships)

```markdown
Quick update: BloodUp is now at `v1.0.0` (2.19 MB pure-Rust binary + lockstep `uses: TargetZero1/bloodup@v1` GitHub Action), with Scoop/Winget/Homebrew/`cargo-binstall` manifests, `thorn` Ed25519 `.v2.sig` verification, `UPGRADE.md` + `api-diff.txt` digests, `SKILL.md` sync (#3980), and Windows tombstone reaping. Verified against Blood `v0.0.28` / `v0.0.29`.
```
