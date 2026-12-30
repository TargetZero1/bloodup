# BloodUp

Cross-platform toolchain manager, environment doctor, and CLI suite installer for the [Blood](https://github.com/anomalyco/blood) programming language.

`bloodup` brings multi-version Blood management to Windows, Linux, and macOS (including the Windows workflow that upstream `blood toolchain install` and `blood update` do not yet implement), verifies every archive fail-closed, preserves Blood's proof cache timestamps, and installs `thorn` plus the 11 first-party Blood CLI tools.

## Features

- **Multi-version toolchain management** aligned with Blood's native dispatcher (`~/.blood/toolchains/v<ver>` on POSIX, `%LOCALAPPDATA%\Blood\toolchains\v<ver>` on Windows).
- **Windows `.blood-proof-mtimes` restoration**: decodes 8-byte little-endian .NET `DateTime.Ticks` timestamps so K2 proof caches stay valid across ZIP extraction.
- **Hardlink proxy shims** (`argv[0]` dispatch) that work in terminals, IDEs, and CI without Windows symlinks or Developer Mode.
- **Dual release source**: uses `anoma.ly/release/<app>/cli/stable.json` (checking `revoked_versions`) and falls back to GitHub Releases with fail-closed `SHA256SUMS.txt` verification.
- **Unified CLI suite**: manage `thorn`, `bgrep`, `bfd`, `bdu`, `bjq`, `bawk`, `bpm`, `bcsv`, `bdiff`, `bsort`, `btoml`, and `blood-tools`.
- **Cross-platform `bloodup doctor`**: checks AVX2 (`#4092`), Clang, `lld-link`/`wasm-ld`, MSVC Build Tools + Windows SDK, ambient `INCLUDE` (`#7991`), `LongPathsEnabled` (`#2108`), `glibc`/musl, POSIX `0022` permissions, `BLOOD_HOME` mismatch (`#3492`), PATH shadowing, `std-store/sysroot.k2` (`#11881`), and cache usage.
- **Pure Rust, compact binary**: workspace-wide `unsafe_code = "forbid"`, sync `ureq` + `rustls` (no `tokio`).

## Quick Start

```sh
# Diagnose your environment before installing
bloodup doctor

# Install latest stable Blood and set it as default
bloodup install latest

# Install a pinned version without switching default
bloodup install 0.0.27 --no-default

# Offline install from verified local files
bloodup install 0.0.27 --archive blood-0.0.27-windows-x86_64.zip --checksums SHA256SUMS.txt

# List, switch, inspect, or remove toolchains
bloodup list
bloodup default 0.0.27
bloodup which
bloodup run 0.0.27 -- check
bloodup uninstall 0.0.26

# Manage thorn and first-party Blood CLI tools
bloodup tools list
bloodup tools install thorn
bloodup tools install bgrep bjq

# Inspect or prune Blood caches (v1/pkgs, objs, k2-std)
bloodup cache status
bloodup cache prune --dry-run --max-gb 10
```

## Toolchain Resolution Precedence

1. `BLOOD_TOOLCHAIN` environment variable (`X.Y.Z` or `local`)
2. Nearest ancestor `workspace.blood` or `package.blood` `toolchain: "X.Y.Z"` pin
3. Nearest ancestor `.blood-version` file
4. Default version in `settings.toml`
5. Latest installed toolchain (fallback)

## Current Limitations

- `anomalyco/blood` is pre-alpha and only publishes prebuilt compiler binaries for `linux-x86_64`, `linux-arm64`, `macos-arm64`, and `windows-x86_64` (no Intel Mac, no Windows ARM64, no non-AVX2 Linux compiler yet).
- The root `action.yml` (`uses: TargetZero1/bloodup@v1`) GitHub Action is planned for `v0.2.0`.
- `thorn` Ed25519 signature verification and automatic `UPGRADE.md`/`SKILL.md` sync are planned for `v0.3.0`.

## Building from Source

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p bloodup
```

## License

MIT
