use std::path::PathBuf;
use std::process::ExitCode;

use bloodup_core::BloodPaths;
use bloodup_doctor::{CheckStatus, run_doctor};

pub fn run(json: bool) -> Result<ExitCode, String> {
    let paths = BloodPaths::resolve().map_err(|e| e.to_string())?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let report = run_doctor(&paths, &cwd);

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    } else {
        println!("bloodup doctor ({})", report.target);
        for check in &report.checks {
            let tag = match check.status {
                CheckStatus::Pass => "PASS",
                CheckStatus::Warn => "WARN",
                CheckStatus::Fail => "FAIL",
            };
            println!("  [{tag}] {:<20} {}", check.id, check.summary);
            if let Some(fix) = &check.fix {
                println!("         fix: {fix}");
            }
        }
        println!(
            "summary: {} passed, {} warnings, {} failed",
            report.pass_count(),
            report.warn_count(),
            report.fail_count()
        );
    }

    if report.has_failures() {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}
