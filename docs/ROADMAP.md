# Roadmap

BloodUp ships in focused vertical slices toward a lockstep `v1.0.0` CLI + GitHub Action release.

## Phase 0 / Cycle 1 (`v0.1.0`)
- [x] Workspace architecture, ADR 001, community kit, and release build script.
- [x] `bloodup-core`: targets, versions, `workspace.blood`/`package.blood` & `.blood-version` pins, native POSIX/Windows paths, fail-closed `SHA256SUMS` parser, tool catalog.
- [x] `bloodup-archive`: safe `.tar.gz`/`.zip` extractor, POSIX nanosecond mtimes & `go-w` normalization, full Windows `.blood-proof-mtimes` decoder, `sysroot.k2` verification, atomic staging.
- [x] `bloodup-net`: `ureq` + `rustls` HTTPS client, `anoma.ly` schema v1 manifest client (`revoked_versions`), GitHub Releases fallback, streaming SHA-256 verification.
- [x] `bloodup-doctor`: cross-platform diagnostics covering `#4092`, `#7991`, `#2108`, `#3492`, `#11881`, compilers/linkers, PATH shadowing, and cache health.
- [x] `bloodup-shim` & `bloodup` CLI: hardlink `argv[0]` proxy shims, isolated smoke test, safe Windows `REG_EXPAND_SZ` PATH updater, full CLI surface, `self-replace` self-update, shell completions.

## Phase 1 / Cycle 2 (`v0.2.0`)
- [x] Root `action.yml` (`node24` TypeScript Action bundled via `esbuild` to `dist/main.cjs` + `dist/post.cjs`).
- [x] Full `.blood-proof-mtimes` restoration on Windows GitHub runners inside the Action.
- [x] Correct `v1/pkgs` package caching (`#12527`) plus optional `objs/` and `BLOOD_DB` caching (`#8962`).
- [x] Restored toolchain cache validation (`#641`), compiler problem matcher, and `node --test` integration tests.

## Phase 2 / Cycle 3 (`v0.3.0`)
- [x] Print `UPGRADE.md` highlights and `api-diff.txt` summary when upgrading Blood versions.
- [x] Optional agent `SKILL.md` refresh on upgrade (`#3980`).
- [x] `thorn` Ed25519 `.v2.sig` signature verification.
- [x] Windows tombstone reaper for locked `std-store` files during live upgrades.
- [x] Offline mirror support (`BLOODUP_DIST_SERVER` / `BLOODUP_MIRROR`).

## Phase 3 / Cycle 4 (`v0.4.0`)
- [x] Scoop manifest (`bucket/bloodup.json`), WinGet YAML manifests, Homebrew formula, and `cargo-binstall` metadata.
- [x] Reproducible `docs/bench.ps1` measuring binary size, cold start, shim overhead, and archive extraction speed.
- [x] `docs/LAUNCH.md` drafts for Show HN, `r/rust`, `r/opencode`, and `anomalyco/blood#8454`.

## Milestone (`v1.0.0`)
- [x] Lockstep `v1.0.0` CLI + root `action.yml` release with floating `v1` tag.
- [x] Verified live against `anomalyco/blood` `v0.0.29` and `thorn` `v0.3.17`.
- [x] Hand off PyBlood track to active `TargetZero1/pyblood` repo.
