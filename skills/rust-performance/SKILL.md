---
name: rust-performance
description: Make Rust code faster with evidence instead of guesses. Use when asked to optimize, speed up, or reduce memory in Rust code, when writing hot loops, or when adding benchmarks and profiling.
---

# Rust performance

**Measure, change one thing, measure again.** Most "optimisations" done without a profiler make code harder to read and no faster.

## Step 0: are you measuring a release build?

Debug builds can be 10–100× slower. Always benchmark with `--release`. For profiling, keep symbols:

```toml
[profile.release]
debug = "line-tables-only"

[profile.bench]
debug = true
```

## Step 1: find the hot spot

- `cargo flamegraph` (Linux `perf` / macOS `dtrace`) — where time goes.
- `samply record ./target/release/app` — interactive profiler in the browser.
- `dhat` or `heaptrack` — where allocations come from.
- `tokio-console` — for async tasks that are slow because they wait, not compute.

Only optimise what shows up at the top of the profile.

## Step 2: benchmark it

Use `criterion` (or `divan`) in `benches/`. Wrap inputs in `std::hint::black_box` so the compiler can't optimise the work away. Record the numbers before and after each change.

## Usual wins, in rough order of payoff

1. **Better algorithm or data structure.** O(n²) → O(n log n) beats any micro-optimisation. Use `HashMap`/`HashSet` for lookups, `BTreeMap` when you need order, `VecDeque` for queues.
2. **Fewer allocations.**
   - `Vec::with_capacity`, `String::with_capacity` when the size is known.
   - Reuse buffers across loop iterations (`buf.clear()` instead of a new `Vec`).
   - Borrow (`&str`, `&[T]`) instead of cloning; `Cow` when you only sometimes need to own.
   - Avoid `format!` / `to_string()` in hot loops; `write!` into a reused `String`.
3. **Iterators over index loops.** They remove bounds checks and are easy to parallelise with `rayon` (`.par_iter()`).
4. **Faster hashing** for non-adversarial keys: `rustc-hash` (`FxHashMap`) or `ahash`. Keep the default SipHash for keys from untrusted input.
5. **Buffered I/O.** Wrap files and sockets in `BufReader` / `BufWriter`; lock stdout once (`std::io::stdout().lock()`) when printing a lot.
6. **Smaller hot data.** Keep frequently-accessed structs small; move rarely-used fields behind a `Box`. Check sizes with `std::mem::size_of`.
7. **Release profile tuning** (measure each):

```toml
[profile.release]
lto = "fat"
codegen-units = 1
panic = "abort" # only if you never catch panics
```

## Things that rarely help

- `#[inline(always)]` everywhere — let the compiler decide; use `#[inline]` only on small cross-crate functions.
- `unsafe` to skip bounds checks — first try iterators or a slice length assert before the loop (`assert!(i < v.len())`), which lets LLVM remove the checks safely.
- Replacing `Vec` with linked lists or exotic collections without measurements.

## Report your results

When you finish, state: what you measured, the before/after numbers, the hardware, and what you changed. "Faster" without numbers is not a result.

## Checklist

- [ ] Profiled a release build before changing code.
- [ ] Benchmarks exist for the hot path, with before/after numbers.
- [ ] Each change is justified by a measurement.
- [ ] Readability was not sacrificed for gains under ~5%.
