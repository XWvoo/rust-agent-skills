---
name: rust-code-review
description: Review Rust code or a Rust pull request thoroughly and give prioritized, actionable feedback. Use when asked to review, audit, or critique Rust code, or as a final self-check before finishing any Rust change.
---

# Reviewing Rust code

Run the tools first, then read the code. Report findings **ordered by severity**, each with a file/line, the problem, and a concrete fix.

## 1. Run the tools

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo doc --no-deps            # broken intra-doc links show up here
cargo deny check               # if configured
```

Anything these catch is a finding; don't repeat it manually.

## 2. Read for these, in priority order

**Correctness (blockers)**
- Logic errors, off-by-one, integer overflow on untrusted input (use `checked_*` / `saturating_*`).
- `unwrap()` / `expect()` / indexing (`v[i]`) that can panic on external input.
- `as` casts that silently truncate or change sign (`u64 as u32`, `i64 as usize`) — prefer `try_from`.
- Errors swallowed with `let _ =`, `.ok()`, or `unwrap_or_default()` where failure matters.
- Async: blocking calls in async code, lock guards across `.await`, non-cancel-safe `select!` branches. (See `rust-async-tokio`.)
- `unsafe` without a valid `// SAFETY:` justification. (See `rust-unsafe`.)

**Security**
- Untrusted input reaching paths (path traversal), shell commands, SQL strings, or format strings.
- Secrets in logs or `Debug` output — wrap them (`secrecy::SecretString`) or implement `Debug` manually.
- Unbounded allocation from input sizes (`Vec::with_capacity(len_from_network)`).

**Design**
- Public API: naming, missing `Debug`, bare `bool` parameters, public fields, missing `#[non_exhaustive]`. (See `rust-api-design`.)
- Error types: library returning `anyhow`, stringly-typed errors, lost context. (See `rust-error-handling`.)
- Needless `clone()`, `&String` / `&Vec<T>` parameters, `Rc<RefCell<>>` where ownership is clear. (See `rust-ownership-borrowing`.)
- Functions over ~50 lines or with deep nesting — suggest early returns, `let ... else`, helper functions.

**Tests and docs**
- New behaviour without tests; bug fix without a regression test.
- Public items without doc comments or examples.

**Style (nits — mark as optional)**
- Idioms: `if let` / `let else` over `match` with one arm, iterator chains over manual index loops, `?` over `match` on `Result`.
- Naming consistency.

## 3. Write the review

Use this format:

```
## Summary
One or two sentences: overall quality and whether it is ready to merge.

## Blockers
1. `src/parse.rs:42` — `len as u32` truncates lengths over 4 GiB. Use `u32::try_from(len)?`.

## Should fix
1. ...

## Nits (optional)
1. ...

## What's good
- ...
```

Be specific: show the fix in a code snippet when it is short. Don't pad the review with praise or speculative issues; if a category has nothing, omit it.
