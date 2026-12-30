# Changelog

All notable changes to BloodUp will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
