---
name: rust-cli
description: Build polished command-line tools in Rust with clap, proper exit codes, stdout/stderr discipline, config files, logging, and testable structure. Use when creating or improving a Rust CLI, adding subcommands or flags, or making a CLI script-friendly.
---

# Building CLIs in Rust

## Recommended crates

| Need | Crate |
|---|---|
| Argument parsing | `clap` with the `derive` feature |
| Errors | `anyhow` |
| Logging | `tracing` + `tracing-subscriber` (with `env-filter`) |
| Progress bars | `indicatif` |
| Colour | `anstream` / `owo-colors` (respect `NO_COLOR`) |
| Config | `serde` + `toml`, paths from `directories` |
| Testing | `assert_cmd` + `predicates` + `insta` |

## Skeleton

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};

/// Short description shown in --help.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Increase log verbosity (-v, -vv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    verbose: u8,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Count lines in files
    Count {
        /// Files to read ("-" for stdin)
        #[arg(required = true)]
        paths: Vec<std::path::PathBuf>,
        /// Output JSON instead of text
        #[arg(long)]
        json: bool,
    },
}

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    match run(cli) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Count { paths, json } => my_tool::count(&paths, json),
    }
}
```

`{err:#}` prints the anyhow context chain on one line; use `{err:?}` for the multi-line version with `Caused by:`.

## Rules for script-friendly CLIs

- **stdout is for data, stderr is for humans.** Logs, progress, warnings, and errors go to stderr so `tool | jq` works.
- **Exit codes:** 0 success, 1 general failure, 2 usage error (clap does this). Document any others.
- Offer `--json` (or `--format json`) for machine-readable output.
- Support `-` for stdin/stdout where a path is expected.
- Disable colour and progress bars when output is not a terminal (`std::io::IsTerminal`) or `NO_COLOR` is set.
- Handle broken pipes quietly: piping into `head` should not print a panic.
- Never prompt interactively when stdin is not a terminal; provide `--yes` / `--force`.
- Read configuration in this order (later wins): defaults → config file → environment variables → flags.

## Structure for testability

- `main.rs` parses arguments and maps errors to exit codes. Everything else lives in `lib.rs`.
- Write to a `&mut impl Write` instead of calling `println!` directly so tests can capture output.
- End-to-end tests with `assert_cmd`:

```rust
#[test]
fn count_reports_lines() {
    assert_cmd::Command::cargo_bin("my-tool").unwrap()
        .args(["count", "tests/fixtures/three_lines.txt"])
        .assert()
        .success()
        .stdout("3\n");
}
```

## Polish

- Good `--help`: every argument has a doc comment; add `#[command(after_help = "EXAMPLES: ...")]`.
- Shell completions via `clap_complete`, man pages via `clap_mangen`.
- Prebuilt binaries via `cargo-dist`; `cargo install` support via crates.io.

## Checklist

- [ ] Data on stdout, everything else on stderr.
- [ ] Meaningful exit codes; errors show context.
- [ ] `--json` or other machine-readable output where useful.
- [ ] No colour or prompts when not on a TTY.
- [ ] `assert_cmd` tests cover the main commands.
