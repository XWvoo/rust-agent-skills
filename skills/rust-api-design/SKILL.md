---
name: rust-api-design
description: Design public Rust APIs that are idiomatic, hard to misuse, and easy to evolve. Use when creating or changing pub types, traits, functions, or modules in a library crate, naming things, or deciding on builders, newtypes, generics, and trait impls.
---

# Rust API design

Based on the official Rust API Guidelines. A good Rust API makes the correct use easy and the incorrect use **fail to compile**.

## Naming (RFC 430)

- Types, traits, enum variants: `UpperCamelCase`. Functions, methods, modules, variables: `snake_case`. Constants: `SCREAMING_SNAKE_CASE`.
- Acronyms are one word: `HttpClient`, `Uuid` — not `HTTPClient`.
- Conversions: `as_` (cheap, borrowed → borrowed), `to_` (expensive or owned result), `into_` (consumes self).
- Getters have no `get_` prefix: `fn name(&self) -> &str`.
- Iterator methods: `iter()`, `iter_mut()`, `into_iter()`.
- Constructors: `new`, plus `with_capacity`, `from_parts`, etc. Fallible constructors return `Result`.

## Make invalid states unrepresentable

- **Newtypes** for values that are easy to mix up: `struct UserId(u64)`, `struct Meters(f64)`. Validate in the constructor and keep the field private.
- **Enums instead of booleans**: `connect(Mode::Tls)` beats `connect(true)`.
- **Enums instead of `Option` combinations**: if `a` and `b` are never both set, they are variants, not two `Option` fields.
- **Typestate** for strict sequences (e.g. `Request<Unsent>` → `Request<Sent>`) when misuse is costly.

## Constructors and builders

- Up to ~3 required arguments: a plain `new(...)`.
- Many optional settings: a builder.

```rust
let client = Client::builder()
    .timeout(Duration::from_secs(10))
    .user_agent("my-app/1.0")
    .build()?;
```

- Implement `Default` when there is a sensible default; derive it where possible.

## Flexible, cheap parameters

- Accept `impl AsRef<str>`, `impl AsRef<Path>`, `impl Into<String>` when you would otherwise force callers to convert.
- Accept `impl IntoIterator<Item = T>` instead of `Vec<T>` when you only iterate.
- Don't overdo generics: each generic function is monomorphised. For rarely-called APIs, `&dyn Trait` or concrete types are fine.

## Implement the common traits

Eagerly derive or implement where it makes sense: `Debug` (always, for public types), `Clone`, `PartialEq`/`Eq`, `Hash`, `Default`, `PartialOrd`/`Ord`, `Display` for user-facing types, `From` for natural conversions, `serde::Serialize`/`Deserialize` behind a `serde` feature.

Do **not** implement `Deref` to fake inheritance. `Deref` is for smart pointers.

## Keep room to evolve

- `#[non_exhaustive]` on public enums and on structs that may gain fields.
- Keep fields private; expose methods. Public fields are a permanent promise.
- Use the sealed-trait pattern for traits users should call but not implement.
- Re-export types from dependencies that appear in your public API, or avoid exposing them.
- Breaking changes require a semver-major bump. Check with `cargo semver-checks` before releasing.

## Documentation

- Every public item has a doc comment. The first line is one sentence summarising it.
- Include `# Examples` with a doc test, and `# Errors` / `# Panics` / `# Safety` sections where they apply.
- Add `#![warn(missing_docs)]` to library crates.

## Checklist

- [ ] Names follow the conventions above.
- [ ] No bare `bool` or primitive parameters that could be swapped by mistake.
- [ ] Public types implement `Debug` and the relevant common traits.
- [ ] Public enums are `#[non_exhaustive]` unless they are truly closed.
- [ ] Every public item is documented with an example.
