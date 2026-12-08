---
name: rust-unsafe
description: Write, review, or avoid unsafe Rust safely. Use when code contains or needs an unsafe block, raw pointers, FFI, transmute, MaybeUninit, unsafe impl Send/Sync, or when reviewing soundness of unsafe code.
---

# Unsafe Rust

`unsafe` does not turn off the borrow checker. It lets you do five extra things and makes **you** responsible for upholding Rust's rules there. One unsound block can break safety for the entire program.

## First: do you need it?

Before writing `unsafe`, try in order:
1. A safe std API (`split_at_mut`, `chunks_exact`, `slice::from_ref`, `mem::take`, `Cell`).
2. A well-reviewed crate (`bytemuck` for casting, `zerocopy` for byte views, `memchr`, `parking_lot`).
3. A design change that removes the need.

Performance alone is rarely a valid reason. Benchmark first (see `rust-performance`).

## Rules for every unsafe block

1. **Keep it tiny.** One operation per block, not whole functions.
2. **Write a `// SAFETY:` comment** directly above it, explaining why each requirement of the operation is met *right here*:

```rust
let bytes = &buf[..len];
// SAFETY: `len <= buf.len()` was checked above, and `buf` is valid UTF-8
// because it was produced by `String::into_bytes` in `encode()`.
let text = unsafe { std::str::from_utf8_unchecked(bytes) };
```

3. **`unsafe fn` gets a `# Safety` doc section** listing every precondition the caller must uphold.
4. **Wrap it in a safe API.** Unsafe code belongs inside a module whose public interface is safe, with private fields so callers cannot break the invariants.
5. Enable `#![deny(unsafe_op_in_unsafe_fn)]` (default in edition 2024) and the clippy lint `undocumented_unsafe_blocks`.

## Common sources of undefined behaviour

- Creating two `&mut` to the same data, or a `&mut` while a `&` is live — even if never used.
- Dereferencing null, dangling, or misaligned pointers.
- Reading uninitialised memory (use `MaybeUninit`, never `mem::uninitialized`).
- Producing an invalid value: a `bool` that isn't 0/1, an out-of-range enum discriminant, a null `&T`, non-UTF-8 `str`.
- `transmute` between types with different layouts. Prefer `from_ne_bytes`, `as` casts, `bytemuck::cast`.
- `unsafe impl Send/Sync` on a type that contains non-thread-safe interior mutability.
- Data races through raw pointers.

## FFI

- Use `extern "C"` and `#[repr(C)]` structs; generate bindings with `bindgen` or write a `-sys` crate.
- Never let a panic unwind across an FFI boundary; catch it with `std::panic::catch_unwind` or use `extern "C-unwind"` deliberately.
- Convert strings with `CString` / `CStr`; check for null pointers from C.
- Document who owns and frees every pointer.

## Verify

- Run tests under **Miri**: `cargo +nightly miri test`. It detects many kinds of UB in unsafe code.
- Use sanitizers for FFI-heavy code: `RUSTFLAGS="-Zsanitizer=address" cargo +nightly test`.
- Fuzz parsers and decoders with `cargo fuzz`.

## Checklist

- [ ] A safe alternative was considered and rejected for a stated reason.
- [ ] Every unsafe block is minimal and has a `// SAFETY:` comment.
- [ ] Every `unsafe fn` documents its `# Safety` contract.
- [ ] Invariants are protected by private fields behind a safe API.
- [ ] Tests pass under Miri.
