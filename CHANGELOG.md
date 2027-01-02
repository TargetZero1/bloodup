# Changelog

All notable changes to BloodUp will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.1] - 2027-01-02

### Fixed
- Exposed archive-based Blood CLI tool binaries (`bgrep` through `bwc` and `blood-tools`) into `<root>/bin/` during `bloodup tools install` and `update`, with Windows tombstone replacement, tombstone reaping, and user PATH verification. Fails loudly if an archive omits the expected executable.
- Updated GitHub Action `installExtraTool` to resolve flat, `bin/`, and single-wrapper extracted tool binaries and throw if the expected executable is missing.
- Verified all 20 first-party tool manifests (`thorn` + 19 CLI tools) live against `anoma.ly` and Blood `v0.0.30`.

## [1.1.0] - 2027-01-01

### Added
- Added 8 newly published first-party Blood CLI tools to the catalog (both Rust CLI and GitHub Action): `bbat`, `bbench`, `bfzf`, `blood-loc`, `blood-sd`, `bmd`, `bsed`, and `bwc` (`thorn` + 19 CLI tools total).
- Updated `bloodup doctor` Clang floor checks for Blood `v0.0.30`: non-Windows AArch64 (`linux-arm64`, `macos-arm64`) now checks for upstream Clang 18+ or Apple Clang 17+.
- Verified live against `anomalyco/blood` `v0.0.30` (`anoma.ly` stable manifest `sequence: 11`).

## [1.0.0] - 2027-01-01

### Changed
- First stable lockstep release for both the `bloodup` Rust CLI and the root `action.yml` (`uses: TargetZero1/bloodup@v1` floating major tag).
- Verified live against `anomalyco/blood` `v0.0.29` (`anoma.ly` stable manifest `sequence: 10`, `CACHE_FORMAT=52`, `OLDEST_CHECKOUT_PIN=0.0.29`) and `anomalyco/thorn` `v0.3.17`.
- Updated Scoop, WinGet, Homebrew, benchmarks, README, and brand assets to `v1.0.0`.

## [0.4.0] - 2027-01-01

### Added
- Scoop manifest (`bucket/bloodup.json`) with live `v0.4.0` SHA-256 hash and `autoupdate` config.
- WinGet manifests (`packaging/winget/TargetZero1.BloodUp/*.yaml`, schema `1.10.0`) using nested portable zip install.
- Homebrew formula (`packaging/homebrew/bloodup.rb`) and `[package.metadata.binstall]` in `apps/cli/Cargo.toml`.
- Reproducible benchmark script (`docs/bench.ps1`) and recorded Windows x64 results (`docs/bench_results.json`).
- Honest launch drafts in `docs/LAUNCH.md` for Show HN, `r/rust`, `r/opencode`, and `anomalyco/blood#8454`.

## [0.3.0] - 2026-12-30

### Added
- Ed25519 `.v2.sig` signature verification for raw `thorn` binaries using the pinned public key from `anomalyco/thorn/.github/release/sign.sh` (`aws-lc-rs`, zero new binary dependencies).
- Automatic `UPGRADE.md` digest and `api-diff.txt` count summary when upgrading Blood, plus a reminder when a `.blood-version` file exists (since `blood rewrite --apply` skips it).
- `bloodup install --refresh-skill` and `bloodup skill sync [--version VER] [--dest PATH]` to copy `SKILL.md` from an installed toolchain (`#3980`).
- Windows tombstone fallback (`remove_or_tombstone`) and automatic reaper (`reap_tombstones`) on `install`, `uninstall`, and `cache prune` for locked memory-mapped `std-store` files.
- Offline/enterprise mirror precedence: `BLOODUP_DIST_SERVER` -> `BLOODUP_MIRROR` -> `BLOOD_RELEASE_URL` -> `https://anoma.ly`.

## [0.2.0] - 2026-12-30

### Added
- Root `action.yml` (`uses: TargetZero1/bloodup@v0.2.0`, `node24` TypeScript runtime bundled via `esbuild` to `dist/main.cjs` and `dist/post.cjs`).
- Support for all 4 published Blood runner targets in the Action: `linux-x64`, `linux-arm64` (`#3297`), `macos-arm64`, and `windows-x64`.
- Full Windows `.blood-proof-mtimes` restoration inside the Action (strict ASCII/ordinal sort, 100-ns .NET ticks converted to UTC mtimes, sidecar cleanup).
- Real `v1/pkgs` package caching (`#12527`) with `enable-cache: auto` (skips saving on `release` events), plus optional `cache-objects` (`objs/`) and `cache-blood-db` (`BLOOD_DB`, `#8962`).
- Cache-restored toolchain validation (`#641` and `#11881`) verifying `std-store/sysroot.k2`, `.archive-sha256` provenance, and isolated `blood --version` smoke test.
- Optional `thorn` and first-party CLI tool installation (`tools: "bgrep,bjq"` or `"all"`), `blood-cpu` export, and `.github/blood-problem-matcher.json` inline PR diagnostic annotations.
- Automated `node --test` unit and integration tests covering target detection, pin parsing, fail-closed checksum/manifest checks, proof mtimes restoration, cache validation, cache paths, and problem matcher regex.

## [0.1.0] - 2026-12-30

### Added
- Multi-crate pure-Rust workspace (`bloodup-core`, `bloodup-archive`, `bloodup-net`, `bloodup-doctor`, `bloodup-shim`, `bloodup` CLI) with workspace-wide `unsafe_code = "forbid"`.
- Strict `BloodVersion`, `Target`, `SHA256SUMS` fail-closed parser, `workspace.blood`/`package.blood` `toolchain:` pin parser, and `.blood-version` fallback.
- Native toolchain path alignment matching `anomalyco/blood`'s dispatcher (`~/.blood/toolchains/v<ver>` on POSIX, `%LOCALAPPDATA%\Blood\toolchains\v<ver>` on Windows) and `v1/pkgs` cache layout.
- Safe `.tar.gz` and `.zip` archive extractor rejecting traversal, symlinks, hardlinks, and special files, preserving POSIX nanosecond mtimes and `go-w` permissions.
- Full Windows `.blood-proof-mtimes` binary decoder restoring exact 100-ns UTC `DateTime.Ticks` timestamps on `std-store/k2-std/<hex>/proofs/` files and verifying `std-store/sysroot.k2`.
- Dual release source client (`anoma.ly/release/<app>/cli/stable.json` schema v1 with `revoked_versions` rejection plus GitHub Releases `SHA256SUMS.txt` fallback) using `ureq` + `rustls`.
- Catalog for `thorn` and the 11 first-party Blood CLI tools (`bgrep`, `bfd`, `bdu`, `bjq`, `bawk`, `bpm`, `bcsv`, `bdiff`, `bsort`, `btoml`, `blood-tools`).
- Cross-platform `bloodup doctor` checking CPU AVX2 (`#4092`), Clang, `lld-link`/`wasm-ld`, MSVC Build Tools & Windows SDK, ambient `INCLUDE` (`#7991`), `LongPathsEnabled` (`#2108`), `glibc`/musl, POSIX `0022` permissions, `BLOOD_HOME` mismatch (`#3492`), PATH shadowing, `sysroot.k2` (`#11881`), and cache usage.
- Hardlink-first `argv[0]` proxy shim dispatcher, isolated `blood --version` smoke check, safe Windows `HKCU\Environment\Path` updater (`REG_EXPAND_SZ`), cache status/prune, shell completions, and `self-replace` self-update.
