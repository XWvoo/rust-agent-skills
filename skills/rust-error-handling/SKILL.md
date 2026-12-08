---
name: rust-error-handling
description: Design and write Rust error handling the idiomatic way. Use when adding error types, choosing between thiserror and anyhow, replacing unwrap/expect, propagating errors with ?, or adding context to failures in Rust code.
---

# Rust error handling

Errors in Rust are values. Good error handling means the caller can **decide what to do** and the human reading a log can **see what went wrong and where**.

## Decide first: library or application?

| Code you are writing | Use | Why |
|---|---|---|
| Library crate (others call it) | `thiserror` enum | Callers need to `match` on variants |
| Binary / application / CLI | `anyhow::Result` + `.context()` | You only need to report the error well |
| Both in one workspace | `thiserror` in lib crates, `anyhow` in the bin crate | Keep the boundary clean |

Never return `anyhow::Error` from a public library API. Never return `Box<dyn Error>` from a library unless the crate is tiny and has no recoverable errors.

## Library errors with `thiserror`

```rust
use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConfigError {
    #[error("config file not found: {path}")]
    NotFound { path: std::path::PathBuf },

    #[error("invalid value for `{key}`: {reason}")]
    Invalid { key: String, reason: String },

    #[error("failed to read config")]
    Io(#[from] std::io::Error),

    #[error("failed to parse config")]
    Parse(#[from] toml::de::Error),
}
```

Rules:
- One error enum per module or per domain area, not one giant crate-wide enum.
- Messages are lowercase, no trailing period, and do **not** repeat the source error's text (the source is printed by the reporter via `source()`).
- Use `#[from]` only when the conversion is unambiguous. If two call sites produce the same `io::Error` for different reasons, use separate variants and `.map_err(...)`.
- Add `#[non_exhaustive]` on public enums so adding variants is not a breaking change.
- Carry the data a caller needs to react (`path`, `key`), not pre-formatted strings.

## Application errors with `anyhow`

```rust
use anyhow::{bail, Context, Result};

fn load_settings(path: &std::path::Path) -> Result<Settings> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("reading settings from {}", path.display()))?;
    let settings: Settings = toml::from_str(&text).context("parsing settings TOML")?;
    if settings.workers == 0 {
        bail!("`workers` must be at least 1");
    }
    Ok(settings)
}
```

- Add `.context()` at every boundary where the *reason* for the operation is known: "reading settings", not "error".
- Use `with_context(|| ...)` when the message allocates (`format!`), `context("...")` for static strings.
- In `main`, return `anyhow::Result<()>` so the full chain prints with `Caused by:` lines.

## `unwrap`, `expect`, and panics

- `unwrap()` is acceptable in tests, examples, and when the invariant is proven on the line above.
- Otherwise prefer `expect("why this cannot fail")`. The message states the **invariant**, not the failure: `expect("regex is a valid literal")`.
- Never `unwrap()` on: user input, file/network I/O, parsing, environment variables, lock poisoning in library code, or anything from outside the process.
- Panics are for bugs (broken invariants), not for expected failures.

## Converting and propagating

- Prefer `?` over `match` + `return Err(...)`.
- `Option` → `Result`: `.ok_or(MyError::Missing)` or `.ok_or_else(|| ...)` when constructing is expensive; with anyhow: `.context("user has no email")`.
- Do not swallow errors with `let _ = fallible();` unless ignoring is deliberate; leave a comment saying why.
- Logging and returning the same error causes duplicate logs. Either handle it (log + recover) or return it — not both.

## Checklist before you finish

- [ ] Library code exposes typed errors; binaries use `anyhow`.
- [ ] No `unwrap()` on external input outside tests.
- [ ] Every `?` across an I/O or parse boundary has context in the binary.
- [ ] Error messages are lowercase and don't duplicate their source.
- [ ] Public error enums are `#[non_exhaustive]`.

See `examples/error-handling` in this repo for a compiling, tested version of these patterns.
