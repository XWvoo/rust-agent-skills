use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;
use skillcheck::{Report, Severity};

/// Validate Agent Skills (folders with a SKILL.md) before you ship them.
#[derive(Debug, Parser)]
#[command(
    version,
    about,
    after_help = "EXAMPLES:\n  skillcheck skills\n  skillcheck skills/rust-testing --strict\n  skillcheck ~/.claude/skills --json"
)]
struct Cli {
    /// A skill folder, or a folder of skill folders
    #[arg(default_value = "skills")]
    path: PathBuf,

    /// Treat warnings as errors
    #[arg(long)]
    strict: bool,

    /// Print results as JSON
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(2)
        }
    }
}

/// Returns `Ok(true)` when every skill passed.
fn run(cli: &Cli) -> Result<bool> {
    let dirs = skillcheck::discover(&cli.path)
        .with_context(|| format!("reading {}", cli.path.display()))?;
    if dirs.is_empty() {
        anyhow::bail!("no skill folders found in {}", cli.path.display());
    }

    let reports = dirs
        .iter()
        .map(|d| skillcheck::check_skill_dir(d).with_context(|| format!("reading {}", d.display())))
        .collect::<Result<Vec<_>>>()?;

    let errors: usize = reports.iter().map(|r| r.count(Severity::Error)).sum();
    let warnings: usize = reports.iter().map(|r| r.count(Severity::Warning)).sum();

    let mut out = std::io::stdout().lock();
    if cli.json {
        serde_json::to_writer_pretty(&mut out, &reports)?;
        writeln!(out)?;
    } else {
        print_human(&mut out, &reports, errors, warnings)?;
    }

    Ok(errors == 0 && (!cli.strict || warnings == 0))
}

fn print_human(
    out: &mut impl Write,
    reports: &[Report],
    errors: usize,
    warnings: usize,
) -> Result<()> {
    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let paint = |code: &str, text: &str| {
        if color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    };

    for report in reports {
        let label = report
            .name
            .clone()
            .unwrap_or_else(|| report.path.display().to_string());
        let status = if report.count(Severity::Error) > 0 {
            paint("31", "FAIL")
        } else if report.count(Severity::Warning) > 0 {
            paint("33", "WARN")
        } else {
            paint("32", " OK ")
        };
        writeln!(out, "[{status}] {label}")?;
        for issue in &report.issues {
            let sev = match issue.severity {
                Severity::Error => paint("31", "error"),
                Severity::Warning => paint("33", "warning"),
            };
            writeln!(out, "       {sev}: {}", issue.message)?;
        }
    }

    let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    writeln!(
        out,
        "\n{} checked, {}, {}",
        plural(reports.len(), "skill"),
        plural(errors, "error"),
        plural(warnings, "warning")
    )?;
    Ok(())
}
