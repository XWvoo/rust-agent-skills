---
name: rust-testing
description: Write and organize Rust tests well — unit, integration, doc, property-based, snapshot, and async tests. Use when adding tests to Rust code, fixing a bug (write the failing test first), setting up test structure, or making tests faster or less flaky.
---

# Testing Rust code

## Where tests go

| Test kind | Location | Sees |
|---|---|---|
| Unit | `#[cfg(test)] mod tests` at the bottom of the same file | Private items |
| Integration | `tests/*.rs` | Only the public API |
| Doc | ```` ```rust ```` blocks in `///` comments | Public API; doubles as documentation |
| Shared test helpers | `tests/common/mod.rs` | — |

Binary crates: move logic into `src/lib.rs` so integration tests can reach it; keep `main.rs` thin.

## Bug fixes: test first

1. Write a test that reproduces the bug and **watch it fail**.
2. Fix the code.
3. Watch it pass. Keep the test, named after the behaviour (`rejects_empty_username`), not the ticket.

## Writing good tests

- One behaviour per test. Name it as a sentence: `parses_negative_numbers`.
- Arrange / act / assert, with blank lines between them.
- Return `Result` to use `?` instead of `unwrap()` chains:

```rust
#[test]
fn round_trips_through_json() -> Result<(), Box<dyn std::error::Error>> {
    let original = Order::new(42);
    let json = serde_json::to_string(&original)?;
    let parsed: Order = serde_json::from_str(&json)?;
    assert_eq!(parsed, original);
    Ok(())
}
```

- Use `assert_eq!` / `assert_ne!` (they print both values), and `assert!(cond, "message {x}")` with context.
- Check error **variants**, not messages: `assert!(matches!(err, ParseError::Empty))`.
- `#[should_panic(expected = "...")]` only for code whose contract is to panic.

## Async tests

```rust
#[tokio::test]
async fn fetches_user() {
    let server = MockServer::start().await; // e.g. wiremock
    // ...
}
```

For time-dependent logic use `#[tokio::test(start_paused = true)]` and `tokio::time::advance` instead of real sleeps.

## Property-based and snapshot tests

- `proptest` for parsers, encoders, and math: assert properties like "decode(encode(x)) == x" over generated input.
- `insta` for large or structured outputs (CLI output, generated code, JSON): `insta::assert_snapshot!(output)`, review with `cargo insta review`.

## Isolation and flakiness

- No shared mutable global state between tests; tests run in parallel threads.
- Use `tempfile::tempdir()` for filesystem tests, never fixed paths.
- Never depend on wall-clock time, network access, or test order.
- Mock at trait boundaries: define a trait for the external dependency and pass a fake in tests. Don't mock what you own.

## Running

- `cargo test` — everything. `cargo test name_filter` — subset. `cargo test -- --nocapture` — show prints.
- `cargo nextest run` is faster and isolates each test in a process — recommended in CI.
- `cargo test --doc` — doc tests only. Doc tests are slow to compile; keep them short.
- Coverage: `cargo llvm-cov`.

## Checklist

- [ ] New behaviour and every bug fix has a test.
- [ ] Tests assert on error variants, not strings.
- [ ] No real sleeps, network, or fixed temp paths.
- [ ] Public functions have at least one doc-test example.
