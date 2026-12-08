---
name: rust-project-setup
description: Set up or clean up a Rust project the way experienced teams do — Cargo layout, workspaces, lints, clippy config, rustfmt, CI, dependency hygiene, and release settings. Use when creating a new Rust crate or workspace, adding CI, or tidying Cargo.toml.
---

# Rust project setup

## Layout

Single crate:
```
my-tool/
├── Cargo.toml
├── src/
│   ├── main.rs      # thin: parse args, call lib, report errors
│   └── lib.rs       # all logic lives here (testable)
├── tests/           # integration tests
├── benches/         # criterion benchmarks
└── examples/        # runnable examples (cargo run --example x)
```

Workspace (once you have 2+ crates):
```toml
# Cargo.toml (root)
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
edition = "2024"
license = "MIT OR Apache-2.0"
rust-version = "1.85"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }

[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
unwrap_used = "warn"
module_name_repetitions = "allow"
```

Member crates then use `serde.workspace = true` and `[lints] workspace = true`.

## Cargo.toml hygiene

- Use the latest stable edition for new crates.
- Fill in `description`, `license`, `repository`, `readme`, `keywords`, `categories` before publishing.
- Set `rust-version` (MSRV) and test it in CI.
- Turn off default features you don't need: `default-features = false`.
- Put optional integrations behind features (`serde`, `tokio`). Features must be **additive**.
- Version requirements: `"1"` or `"1.4"`, not `"=1.4.2"` unless necessary. Commit `Cargo.lock` for binaries and libraries alike.

## Formatting and lints

- `rustfmt.toml` only if you need to change defaults; most projects use none.
- `cargo fmt --check` and `cargo clippy --all-targets --all-features -- -D warnings` must pass in CI.
- Fix clippy warnings properly. Use `#[allow(clippy::lint_name)]` locally with a reason comment, not crate-wide.

## Dependency hygiene

- `cargo deny check` — licenses, duplicate versions, security advisories, banned crates.
- `cargo audit` — RustSec advisories.
- `cargo machete` or `cargo udeps` — unused dependencies.
- Prefer well-maintained crates with recent releases and many dependents. Fewer dependencies = faster builds and smaller attack surface.

## Minimal CI (GitHub Actions)

```yaml
name: CI
on: [push, pull_request]
env:
  CARGO_TERM_COLOR: always
  RUSTFLAGS: -D warnings
jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy, rustfmt
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all --check
      - run: cargo clippy --all-targets --all-features
      - run: cargo test --all-features
```

## Release builds for binaries

```toml
[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```

Use `cargo-dist` (or `cross` + a release workflow) to publish prebuilt binaries for Linux, macOS, and Windows.

## Checklist

- [ ] Logic in `lib.rs`, thin `main.rs`.
- [ ] Workspace-level dependencies and lints if more than one crate.
- [ ] CI runs fmt, clippy with `-D warnings`, and tests on 3 OSes.
- [ ] `cargo deny` / `cargo audit` in CI.
- [ ] MSRV declared and tested.
