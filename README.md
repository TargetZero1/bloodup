<p align="center"><img src="https://raw.githubusercontent.com/TargetZero1/bloodup/main/docs/logo.png" alt="BloodUp" width="104"></p>

<h1 align="center">BloodUp</h1>

<p align="center"><b>Install, switch, verify, and diagnose Blood in one tiny binary.</b><br>A cross-platform toolchain manager, environment doctor, and CLI suite installer for the <a href="https://github.com/anomalyco/blood">Blood</a> programming language, built in pure Rust.</p>

<p align="center">
  <a href="https://github.com/TargetZero1/bloodup/releases/latest"><img src="https://img.shields.io/github/v/release/TargetZero1/bloodup?style=for-the-badge&amp;logo=github&amp;label=release&amp;color=e5484d" alt="Latest release"></a>
  <a href="https://github.com/TargetZero1/bloodup/releases"><img src="https://img.shields.io/github/downloads/TargetZero1/bloodup/total?style=for-the-badge&amp;label=downloads&amp;color=2563eb" alt="Downloads"></a>
  <a href="https://github.com/TargetZero1/bloodup/stargazers"><img src="https://img.shields.io/github/stars/TargetZero1/bloodup?style=for-the-badge&amp;logo=github&amp;color=eab308" alt="Stars"></a>
  <a href="https://github.com/TargetZero1/bloodup/issues"><img src="https://img.shields.io/github/issues/TargetZero1/bloodup?style=for-the-badge&amp;logo=github&amp;color=7c3aed" alt="Issues"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS%20source-x64%20%2F%20arm64-0078D4?style=flat-square" alt="Platforms">
  <img src="https://img.shields.io/badge/made%20with-Rust%202024-e05a3a?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/unsafe__code-forbid-16a34a?style=flat-square" alt="forbid unsafe_code">
  <img src="https://img.shields.io/badge/binary-2.19%20MB-22c55e?style=flat-square" alt="2.19 MB binary">
  <img src="https://img.shields.io/badge/Blood-v0.0.30%20tested-e5484d?style=flat-square" alt="Blood v0.0.30">
  <img src="https://img.shields.io/badge/license-MIT-555?style=flat-square" alt="MIT License">
</p>

<p align="center">
  <a href="https://github.com/TargetZero1/bloodup/releases/latest"><b>Download latest</b></a> ·
  <a href="#github-action">GitHub Action</a> ·
  <a href="#benchmarks">Benchmarks</a> ·
  <a href="#install">Install</a> ·
  <a href="#why-bloodup">Why BloodUp</a> ·
  <a href="#commands">Commands</a> ·
  <a href="#doctor-and-upstream-gaps">Doctor</a> ·
  <a href="#security-and-privacy">Security</a> ·
  <a href="#for-developers">Developers</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/TargetZero1/bloodup/main/docs/images/bloodup-doctor.png" alt="BloodUp running doctor diagnostics, live update check, and verified install on Windows x64" width="100%">
</p>

> [!WARNING]
> **Official downloads only.** The only official source for BloodUp is [github.com/TargetZero1/bloodup/releases/latest](https://github.com/TargetZero1/bloodup/releases/latest), verified against `SHA256SUMS.txt`.
>
> Blood itself (`anomalyco/blood`) is early pre-alpha with no backward compatibility before `1.0`, and its cryptography and TLS packages are unaudited. BloodUp uses audited `rustls` over HTTPS and enforces `unsafe_code = "forbid"` across the entire workspace. Windows executables are currently unsigned.

<details>
<summary><b>Table of contents</b></summary>

- [Why BloodUp](#why-bloodup)
- [How BloodUp compares](#how-bloodup-compares)
- [GitHub Action](#github-action)
- [Benchmarks](#benchmarks)
- [Install](#install)
- [Commands](#commands)
- [Doctor and upstream gaps](#doctor-and-upstream-gaps)
- [Security and privacy](#security-and-privacy)
- [Community and what's next](#community-and-whats-next)
- [Star History](#star-history)
- [Contributors](#contributors)
- [For developers](#for-developers)
- [License](#license)

</details>

## Why BloodUp

<p align="center"><b>2.19 MB</b> Windows binary · <b>20</b> Blood CLI tools · <b>4</b> Blood targets · <b>0</b> unsafe code · <b>0</b> telemetry</p>

<table>
<tr>
<td width="33%" valign="top"><b>Multi-version on Windows</b><br>Upstream <code>blood toolchain install</code> and <code>blood update</code> only work on POSIX. BloodUp brings full multi-version installs to Windows aligned with Blood's native dispatcher at <code>%LOCALAPPDATA%\Blood\toolchains\v&lt;ver&gt;</code>.</td>
<td width="33%" valign="top"><b>Exact proof cache timestamps</b><br>Windows ZIP files store 2-second DOS timestamps, which invalidates Blood's K2 proof cache. BloodUp decodes <code>.blood-proof-mtimes</code> and restores exact 100-ns UTC .NET ticks on every proof file.</td>
<td width="33%" valign="top"><b>Hardlink proxy shims</b><br>Places <code>blood</code>, <code>bdev</code>, and <code>blood-dev</code> shims in <code>bin/</code> using NTFS hardlinks instead of symlinks, so version switching works in terminals, IDEs, and CI without Admin or Developer Mode.</td>
</tr>
<tr>
<td width="33%" valign="top"><b>Dual release sources</b><br>Reads <code>anoma.ly/release/&lt;app&gt;/cli/stable.json</code> (rejecting <code>revoked_versions</code> and avoiding GitHub API rate limits) and falls back to GitHub Releases with fail-closed <code>SHA256SUMS.txt</code> checks.</td>
<td width="33%" valign="top"><b>One CLI for the full suite</b><br>Installs and updates the Blood compiler plus <code>thorn</code> and all 19 first-party CLI tools (<code>bgrep</code>, <code>bfd</code>, <code>bdu</code>, <code>bjq</code>, <code>bawk</code>, <code>bpm</code>, <code>bcsv</code>, <code>bdiff</code>, <code>bsort</code>, <code>btoml</code>, <code>blood-tools</code>, <code>bbat</code>, <code>bbench</code>, <code>bfzf</code>, <code>blood-loc</code>, <code>blood-sd</code>, <code>bmd</code>, <code>bsed</code>, <code>bwc</code>).</td>
<td width="33%" valign="top"><b>Actionable <code>bloodup doctor</code></b><br>Catches missing AVX2 (<code>#4092</code>), missing Clang/<code>lld-link</code>/MSVC, ambient <code>INCLUDE</code> (<code>#7991</code>), <code>LongPathsEnabled=0</code> (<code>#2108</code>), <code>BLOOD_HOME</code> drift (<code>#3492</code>), PATH shadowing, and corrupt <code>sysroot.k2</code>.</td>
</tr>
</table>

## How BloodUp compares

| Tool | Multi-version Windows | `.blood-proof-mtimes` | `thorn` + 19 CLI tools | Cross-platform `doctor` | `v1/pkgs` cache path |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **BloodUp CLI + Action** | Yes | Yes (100-ns UTC) | Yes | Yes (JSON + fix hints) | Yes (`#12527`) |
| `install.sh` (official) | POSIX only | N/A | No | Minimal | N/A |
| `install.ps1` (official) | Single version overwrite | Yes | No | Windows only | N/A |
| `blood toolchain` (built-in) | POSIX only | No | No | No | Yes |
| Official `setup-blood` Action | No (`#3297`) | No | No | No | No (`#12527`) |

## GitHub Action

Use `TargetZero1/bloodup@v1` on `ubuntu-latest`, `ubuntu-24.04-arm`, `macos-15`, or `windows-latest` with real `v1/pkgs` caching (`#12527`), Windows `.blood-proof-mtimes` restoration, restored cache validation (`#641`), and inline Blood compiler PR annotations:

```yaml
- uses: TargetZero1/bloodup@v1
  with:
    version: auto          # reads workspace.blood, package.blood, or .blood-version; falls back to latest
    enable-cache: auto     # caches v1/pkgs; skips saving on release events
    thorn: true            # optional: install thorn package manager
    tools: bgrep,bjq       # optional: comma-separated tools or "all"
```

| Input | Default | Purpose |
| :--- | :---: | :--- |
| `version` | `auto` | `auto`, `latest`, or exact `X.Y.Z` |
| `working-directory` | `.` | Root directory for pin discovery and cache key hashing |
| `thorn` | `false` | Install `thorn` from `anoma.ly/release` |
| `tools` | `""` | Install first-party CLI tools (`bgrep,bjq` or `all`) |
| `enable-cache` | `auto` | `auto`, `true`, or `false` (`v1/pkgs` cache) |
| `cache-objects` | `false` | Also cache compiled objects (`objs/`) |
| `cache-blood-db` | `false` | Set and cache `BLOOD_DB` across runs (`#8962`) |
| `add-problem-matchers` | `true` | Annotate `.blood` compiler errors and warnings on PRs |
| `blood-cpu` | `""` | Export `BLOOD_CPU` (e.g. `generic` for portable wheels) |
| `github-token` | `github.token` | Avoid API rate limits when resolving GitHub Releases |

Outputs: `blood-version`, `blood-path`, and `cache-hit`.

## Benchmarks

Measured end-to-end on Windows x64 (`v1.0.0` `bloodup.exe`, **2.19 MB**, median of 3 runs after warm-up) via [`docs/bench.ps1`](docs/bench.ps1) (raw output in [`docs/bench_results.json`](docs/bench_results.json)):

| Operation | Median (ms) | Runs (ms) |
| :--- | :---: | :--- |
| Cache status (`cache status --json`) | **28.9 ms** | 34.4, 28.9, 28.5 |
| Tools catalog (`tools list --json`) | **32.1 ms** | 32.1, 30.7, 36.5 |
| CLI startup (`--version`) | **33.5 ms** | 33.5, 42.5, 26.7 |
| Shell completions (`powershell`) | **34.9 ms** | 34.9, 44.3, 32.6 |
| Offline install 50-proof ZIP + SHA-256 + mtimes | **224.1 ms** | 211.2, 224.1, 244.4 |
| Full Windows probe (`doctor --json`) | **363.5 ms** | 363.5, 343.9, 459.2 |

## Install

### Package managers

Windows Scoop bucket (live in this repo):

```powershell
scoop bucket add bloodup https://github.com/TargetZero1/bloodup
scoop install bloodup/bloodup
```

Cargo Binstall metadata is configured in `apps/cli/Cargo.toml`:

```sh
cargo binstall bloodup
```

Winget manifests (`packaging/winget/TargetZero1.BloodUp/`) and Homebrew formula (`packaging/homebrew/bloodup.rb`) are included for submission and local taps.

### Direct downloads (`v1.1.0`)

Grab the latest binary from [GitHub Releases](https://github.com/TargetZero1/bloodup/releases/latest). Every release includes `SHA256SUMS.txt` so you can verify your download.

| Platform | File | Size |
| :--- | :--- | :---: |
| Windows x64 binary | `bloodup.exe` | 2.19 MB |
| Windows x64 archive | `bloodup-v1.1.0-x86_64-pc-windows-msvc.zip` | 1.08 MB |

Verify integrity after downloading:

```powershell
# Windows (PowerShell)
Get-FileHash .\bloodup.exe -Algorithm SHA256
```

```sh
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

<details>
<summary><b>Build from source (Linux, macOS, Windows) and upcoming distribution channels</b></summary>

Build directly with Cargo (Rust 1.88+, Edition 2024):

```sh
git clone https://github.com/TargetZero1/bloodup
cd bloodup
cargo build --locked --release -p bloodup
```

Upcoming in the roadmap ([`docs/ROADMAP.md`](docs/ROADMAP.md)):
- **`v1.0.0`:** Lockstep CLI + Action `v1.0.0` release with floating `@v1` tag, then bootstrap `TargetZero1/pyblood`.

</details>

## Commands

```sh
# Diagnose OS, CPU, compiler, linker, PATH, and cache health
bloodup doctor
bloodup doctor --json

# Check for or install the latest stable Blood release
bloodup update --check --json
bloodup install latest

# Install a pinned version without changing default
bloodup install 0.0.30 --no-default

# Offline install from verified local files
bloodup install 0.0.30 --archive blood-0.0.30-windows-x86_64.zip --checksums SHA256SUMS.txt

# List, switch, inspect, run, or uninstall toolchains
bloodup list
bloodup default 0.0.30
bloodup which
bloodup run 0.0.30 -- check
bloodup uninstall 0.0.29

# Manage thorn and the 19 first-party Blood CLI tools
bloodup tools list
bloodup tools install thorn
bloodup tools install bgrep bjq
bloodup tools install all

# Inspect or prune Blood caches (v1/pkgs, objs, k2-std)
bloodup cache status
bloodup cache prune --dry-run --max-gb 10

# Refresh agent SKILL.md from an installed toolchain (#3980)
bloodup skill sync
bloodup install 0.0.30 --refresh-skill

# Self-update or generate shell completions
bloodup self update
bloodup completions powershell
```

### Toolchain resolution precedence

1. `BLOOD_TOOLCHAIN` environment variable (`X.Y.Z`, or `local` to bypass dispatch)
2. Nearest ancestor `workspace.blood` or `package.blood` `toolchain: "X.Y.Z"` pin
3. Nearest ancestor `.blood-version` file
4. `default_toolchain` in `settings.toml`
5. Latest installed toolchain (fallback)

## Doctor and upstream gaps

BloodUp targets concrete issues tracked in `anomalyco/blood`:

| Issue | What it fixes or detects |
| :--- | :--- |
| `#8454` | Unified `bloodup` installer and updater for the Blood CLI suite |
| `#4092` | Detects missing AVX2 (`x86-64-v3`) before prebuilt Blood crashes with `SIGILL` |
| `#7991` | Warns when ambient `INCLUDE` breaks Clang MSVC auto-discovery on Windows |
| `#2108` | Warns when Windows `LongPathsEnabled` is `0` |
| `#3492` | Warns when `BLOOD_HOME` diverges from Blood's hardcoded dispatcher root |
| `#11881` | Verifies `std-store/sysroot.k2` exists and is non-empty |
| `#12527` | Uses the real `v1/pkgs` cache path instead of stale `pkgs/` |
| `#3297` | Root `action.yml` supports Windows and `linux-arm64` alongside `linux-x64` and `macos-arm64` |
| `#641` | Root `action.yml` validates restored cached toolchains (`sysroot.k2`, SHA-256, smoke test) |
| `#8962` | Optional `cache-objects` (`objs/`) and `cache-blood-db` (`BLOOD_DB`) inputs in the Action |

### Current limitations

- `anomalyco/blood` only publishes prebuilt compiler binaries for `linux-x86_64`, `linux-arm64`, `macos-arm64`, and `windows-x86_64` (no Intel Mac, no Windows ARM64, and no non-AVX2 Linux compiler release yet).
- `thorn` on macOS requires macOS 26+.
- Scoop, Winget, and Homebrew manifests are staged in-repo (`bucket/`, `packaging/`) for submission to upstream registries.

## Security and privacy

Full details live in [`SECURITY.md`](SECURITY.md).

- **Memory safety:** Every crate in the workspace compiles with `unsafe_code = "forbid"`.
- **Fail-closed downloads:** HTTPS TLS 1.2+ only (`ureq` + `rustls`, zero `tokio`), 512 MiB archive cap, 1 MiB checksum file cap, strict `SHA256SUMS` parsing, `revoked_versions` rejection on `anoma.ly` manifests, and pinned Ed25519 `.v2.sig` verification for raw `thorn` binaries (`aws-lc-rs`).
- **Offline mirrors:** Override the release server via `BLOODUP_DIST_SERVER`, `BLOODUP_MIRROR`, or `BLOOD_RELEASE_URL`.
- **Safe extraction:** Validates every entry before writing to disk; rejects `..`, absolute paths, drive prefixes, symlinks, hardlinks, FIFOs, and device nodes; normalizes POSIX `go-w` permissions.
- **Clean release builds:** Built with `opt-level = "z"`, fat LTO, stripping, `panic = "abort"`, `overflow-checks = true`, Rust `--remap-path-prefix`, and MSVC `/d1trimfile` (verified 0 ASCII and 0 UTF-16 local path leaks).
- **Zero telemetry:** No accounts, no tracking, and no background network calls.

## Community and what's next

- **Bug reports and feature requests:** [Open an issue](https://github.com/TargetZero1/bloodup/issues/new/choose)
- **Roadmap:** See [`docs/ROADMAP.md`](docs/ROADMAP.md) (`v1.0.0` shipped; tracking upstream `anomalyco/blood` and `thorn` releases).
- **Changes and contributing:** See [`CHANGELOG.md`](CHANGELOG.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Sibling project:** [PyBlood](https://github.com/TargetZero1/pyblood) (C11 `abi3` Python extensions for Blood).

## Star History

<p align="center">
  <a href="https://star-history.com/#TargetZero1/bloodup&amp;Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=TargetZero1/bloodup&amp;type=Date&amp;theme=dark">
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=TargetZero1/bloodup&amp;type=Date">
      <img alt="Star history chart for TargetZero1/bloodup" src="https://api.star-history.com/svg?repos=TargetZero1/bloodup&amp;type=Date" width="100%">
    </picture>
  </a>
</p>

## Contributors

<p align="center">Thanks to everyone who helps build, test, and report issues on BloodUp.</p>
<p align="center">
  <a href="https://github.com/TargetZero1/bloodup/graphs/contributors">
    <img src="https://contrib.rocks/image?repo=TargetZero1/bloodup" alt="BloodUp contributors">
  </a>
</p>

## For developers

```mermaid
flowchart LR
    Action["action.yml (node24)<br/>dist/main.cjs + dist/post.cjs"]
    CLI["apps/cli (bloodup)<br/>CLI + self-update + completions"]
    Shim["bloodup-shim<br/>argv[0] proxy + PATH + smoke"]
    Doc["bloodup-doctor<br/>OS, CPU, SDK, cache checks"]
    Net["bloodup-net<br/>anoma.ly v1 + GitHub + rustls"]
    Arc["bloodup-archive<br/>safe zip/tar.gz + proof mtimes"]
    Core["bloodup-core<br/>targets, pins, checksums, tools"]

    Action --> Core
    CLI --> Shim
    CLI --> Doc
    CLI --> Net
    CLI --> Arc
    Shim --> Core
    Doc --> Core
    Net --> Core
    Arc --> Core
```

```text
bloodup/
├── action.yml                 Root GitHub Action (node24)
├── action/                    TypeScript source and node --test suite
├── dist/                      Bundled main.cjs and post.cjs for GitHub runners
├── apps/cli/                  bloodup binary and subprocess smoke tests
├── crates/bloodup-core/       Targets, versions, manifest pins, paths, checksums, tool catalog
├── crates/bloodup-archive/    Safe tar.gz/zip extractor and Windows .blood-proof-mtimes decoder
├── crates/bloodup-net/        HTTPS ureq/rustls client for anoma.ly and GitHub Releases
├── crates/bloodup-doctor/     Cross-platform environment and Blood cache diagnostics
├── crates/bloodup-shim/       Hardlink proxy dispatcher, smoke test, safe Windows PATH updater
├── bucket/bloodup.json        Scoop bucket manifest
├── packaging/                 Winget manifests and Homebrew formula
├── scripts/build-windows.ps1  Local path-remapped release builder and SHA256SUMS generator
├── .github/                   Issue/PR templates and blood-problem-matcher.json
└── docs/                      ADR 001, roadmap, bench.ps1, LAUNCH.md, brand assets
```

Requires Rust 1.88+ (Edition 2024) and Node 22+/24+ (for Action builds).

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
npm --prefix action run typecheck && npm --prefix action run build && npm --prefix action test
```

## License

MIT. See [LICENSE](LICENSE). Not affiliated with Anomaly or the Blood project.
