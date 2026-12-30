mod cmd_cache;
mod cmd_doctor;
mod cmd_toolchain;
mod cmd_tools;
mod upgrade_notes;

use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};

#[derive(Debug, Parser)]
#[command(
    name = "bloodup",
    version,
    about = "Cross-platform toolchain manager and doctor for the Blood programming language"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Install a Blood toolchain version (`latest` or `X.Y.Z`)
    Install {
        /// Version to install (`latest` or `X.Y.Z`)
        version: String,
        /// Do not switch the default toolchain after installing
        #[arg(long)]
        no_default: bool,
        /// Install from a local verified archive file
        #[arg(long)]
        archive: Option<std::path::PathBuf>,
        /// Checksums file (`SHA256SUMS.txt`) matching `--archive`
        #[arg(long)]
        checksums: Option<std::path::PathBuf>,
        /// Skip all network requests
        #[arg(long)]
        offline: bool,
        /// Skip running the isolated `blood --version` smoke check
        #[arg(long)]
        skip_smoke: bool,
        /// Skip updating PATH / proxy shims
        #[arg(long)]
        no_modify_path: bool,
        /// Refresh local agent SKILL.md after install (#3980)
        #[arg(long)]
        refresh_skill: bool,
    },
    /// Set the default installed Blood toolchain version
    Default { version: String },
    /// List installed Blood toolchains
    List {
        #[arg(long)]
        json: bool,
    },
    /// Remove an installed Blood toolchain version
    Uninstall { version: String },
    /// Print which Blood toolchain and binary are active in this directory
    Which {
        #[arg(long)]
        json: bool,
    },
    /// Run a command using a specific installed Blood toolchain version
    Run {
        version: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
        args: Vec<String>,
    },
    /// Check for or install the latest stable Blood release
    Update {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        json: bool,
    },
    /// Manage thorn and first-party Blood CLI tools
    Tools {
        #[command(subcommand)]
        action: cmd_tools::ToolsCmd,
    },
    /// Diagnose OS, CPU, compiler, linker, PATH, and cache health
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Inspect or prune Blood caches (`v1/pkgs`, `objs`, `k2-std`)
    Cache {
        #[command(subcommand)]
        action: cmd_cache::CacheCmd,
    },
    /// Sync agent SKILL.md from an installed Blood toolchain (#3980)
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },
    /// Manage bloodup itself
    #[command(name = "self")]
    SelfCmd {
        #[command(subcommand)]
        action: SelfAction,
    },
    /// Generate shell completion scripts
    Completions { shell: Shell },
}

#[derive(Debug, Subcommand)]
enum SkillAction {
    /// Copy SKILL.md from the active (or specified) Blood toolchain
    Sync {
        /// Optional Blood toolchain version (defaults to active)
        #[arg(long)]
        version: Option<String>,
        /// Optional destination file path (defaults to ~/.agents/skills/blood/SKILL.md)
        #[arg(long)]
        dest: Option<std::path::PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum SelfAction {
    /// Update bloodup from GitHub Releases (TargetZero1/bloodup)
    Update,
    /// Show instructions to remove bloodup and its proxy shims
    Uninstall,
}

fn main() -> ExitCode {
    if let Some(code) = bloodup_shim::maybe_dispatch_proxy() {
        return code;
    }

    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Install {
            version,
            no_default,
            archive,
            checksums,
            offline,
            skip_smoke,
            no_modify_path,
            refresh_skill,
        } => cmd_toolchain::install(cmd_toolchain::InstallArgs {
            version,
            no_default,
            archive,
            checksums,
            offline,
            skip_smoke,
            no_modify_path,
            refresh_skill,
        }),
        Commands::Default { version } => cmd_toolchain::set_default(&version),
        Commands::List { json } => cmd_toolchain::list(json),
        Commands::Uninstall { version } => cmd_toolchain::uninstall(&version),
        Commands::Which { json } => cmd_toolchain::which(json),
        Commands::Run { version, args } => cmd_toolchain::run_version(&version, &args),
        Commands::Update { check, json } => cmd_toolchain::update(check, json),
        Commands::Tools { action } => cmd_tools::run(action),
        Commands::Doctor { json } => cmd_doctor::run(json),
        Commands::Cache { action } => cmd_cache::run(action),
        Commands::Skill { action } => match action {
            SkillAction::Sync { version, dest } => {
                let paths = bloodup_core::BloodPaths::resolve().map_err(|e| e.to_string());
                match paths {
                    Ok(p) => {
                        let resolved = match version {
                            Some(v) => {
                                bloodup_core::BloodVersion::parse_str(&v).map_err(|e| e.to_string())
                            }
                            None => {
                                let cwd = std::env::current_dir()
                                    .unwrap_or_else(|_| std::path::PathBuf::from("."));
                                bloodup_shim::resolve_active_toolchain(&p, &cwd)
                                    .map(|r| r.version)
                                    .ok_or_else(|| "no active Blood toolchain found".into())
                            }
                        };
                        resolved.and_then(|ver| {
                            upgrade_notes::sync_skill_md(&p, ver, dest.as_deref()).map(|dst| {
                                println!("synced SKILL.md from Blood {ver} to {}", dst.display());
                                ExitCode::SUCCESS
                            })
                        })
                    }
                    Err(e) => Err(e),
                }
            }
        },
        Commands::SelfCmd { action } => run_self(action),
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            generate(shell, &mut cmd, "bloodup", &mut std::io::stdout());
            Ok(ExitCode::SUCCESS)
        }
    };

    match result {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run_self(action: SelfAction) -> Result<ExitCode, String> {
    match action {
        SelfAction::Update => {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let target = bloodup_core::Target::detect_host().map_err(|e| e.to_string())?;
            let net = bloodup_net::NetClient::new(env!("CARGO_PKG_VERSION"));
            let api_url = bloodup_net::github::github_latest_api_url("TargetZero1/bloodup");
            let json = net
                .get_text(&api_url, 1024 * 1024)
                .map_err(|e| e.to_string())?;
            let latest = bloodup_net::parse_github_latest_tag(&json).map_err(|e| e.to_string())?;
            let current = bloodup_core::BloodVersion::parse_str(env!("CARGO_PKG_VERSION"))
                .map_err(|e| e.to_string())?;
            if latest <= current {
                println!("bloodup {current} is already up to date");
                return Ok(ExitCode::SUCCESS);
            }
            let asset = format!(
                "bloodup-{latest}-{}.exe",
                target.github_triple().map_err(|e| e.to_string())?
            );
            if !target.is_windows() {
                return Err(format!(
                    "bloodup {latest} is available. Download the latest archive from https://github.com/TargetZero1/bloodup/releases/tag/{}",
                    latest.tag()
                ));
            }
            let url = format!(
                "https://github.com/TargetZero1/bloodup/releases/download/{}/{asset}",
                latest.tag()
            );
            let sum_url =
                bloodup_net::github_checksums_url("TargetZero1/bloodup", latest, "SHA256SUMS.txt");
            let sums_text = net.get_checksums(&sum_url).map_err(|e| e.to_string())?;
            let sums = bloodup_core::ChecksumList::parse(&sums_text).map_err(|e| e.to_string())?;
            let expected = sums.lookup(&asset).map_err(|e| e.to_string())?;
            let tmp = std::env::temp_dir().join(format!("bloodup-self-{latest}.exe"));
            net.download_verified(&url, &tmp, Some(expected))
                .map_err(|e| e.to_string())?;
            self_replace::self_replace(&tmp).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(&tmp);
            println!(
                "updated bloodup from {current} to {latest} at {}",
                exe.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        SelfAction::Uninstall => {
            let paths = bloodup_core::BloodPaths::resolve().map_err(|e| e.to_string())?;
            println!("To uninstall bloodup:");
            println!(
                "  1. Remove proxy shims and bloodup binary from {}",
                paths.bin_dir.display()
            );
            println!(
                "  2. Optionally remove installed toolchains at {}",
                paths.toolchains_dir.display()
            );
            println!("  3. Remove {} from your PATH", paths.bin_dir.display());
            Ok(ExitCode::SUCCESS)
        }
    }
}
