---
name: rust-async-tokio
description: Write correct async Rust with Tokio. Use when writing async fn, spawning tasks, using select!, channels, timeouts, or shared state in async code, or when debugging "future is not Send", hangs, blocked runtimes, or cancellation bugs.
---

# Async Rust with Tokio

Async Rust has three classic failure modes: **blocking the runtime**, **holding locks across `.await`**, and **forgetting that futures can be cancelled**. Check for all three in every change.

## 1. Never block inside async code

These block the worker thread and stall every other task on it:
- `std::thread::sleep` → use `tokio::time::sleep`
- `std::fs::*`, `std::net::*` → use `tokio::fs`, `tokio::net`
- Heavy CPU work (hashing, compression, parsing big files) → `tokio::task::spawn_blocking`
- Blocking client libraries (sync DB drivers, `reqwest::blocking`) → `spawn_blocking`, or the async version

```rust
let digest = tokio::task::spawn_blocking(move || expensive_hash(&bytes)).await?;
```

Rule of thumb: if something can take more than ~100µs without an `.await`, it does not belong directly in async code.

## 2. Locks and `.await`

- `std::sync::Mutex` is fine in async code **if the guard is dropped before any `.await`**. It is faster than `tokio::sync::Mutex`.
- Holding a `std::sync::MutexGuard` across `.await` makes the future `!Send` (compile error with `tokio::spawn`) and can deadlock.
- Use `tokio::sync::Mutex` only when you truly must hold the lock across an `.await`.

```rust
// Good: guard lives in a block that ends before .await
let next_id = {
    let mut state = shared.lock().unwrap();
    state.counter += 1;
    state.counter
};
send(next_id).await?;
```

Often a channel to a single owning task (actor pattern) is simpler than a shared lock.

## 3. Cancellation safety

A future is cancelled when it is dropped: losing branch of `select!`, `timeout` expiring, a `JoinHandle` aborted, the client disconnecting.

- In `tokio::select!` loops, only use cancellation-safe operations as branches (`mpsc::Receiver::recv`, `TcpListener::accept`, `sleep`). Reading into a buffer with `read_exact` or `read_line` is **not** cancel-safe — partial data is lost.
- For non-cancel-safe work, create the future once outside the loop, `tokio::pin!` it, and poll `&mut fut` in the `select!`.
- Wrap external calls in `tokio::time::timeout` so nothing can hang forever.

## Spawning tasks

- `tokio::spawn` requires `Send + 'static`: move owned data in (`Arc`, cloned `String`s), not references.
- Keep the `JoinHandle` and `.await` it, or use `tokio::task::JoinSet` for groups. Fire-and-forget tasks swallow panics and errors.
- Bound concurrency: `JoinSet` + a `Semaphore`, or `futures::stream::iter(..).buffer_unordered(n)`. Never spawn one task per item on unbounded input.

## Channels

| Need | Channel |
|---|---|
| Many producers → one consumer | `mpsc` (bounded — choose a capacity) |
| One response to one request | `oneshot` |
| Broadcast events to many | `broadcast` |
| Latest value only (config, status) | `watch` |

Prefer bounded channels; unbounded ones turn slow consumers into memory leaks.

## Graceful shutdown

Use a `tokio_util::sync::CancellationToken` (or a `watch` channel) passed to every long-running task, listen for `tokio::signal::ctrl_c()`, then await all handles with a deadline.

## "future is not `Send`" checklist

1. A `!Send` value (`Rc`, `RefCell`, `std::sync::MutexGuard`) is alive across an `.await` — drop it earlier or scope it in a block.
2. A `Box<dyn Error>` without `+ Send + Sync` is held across `.await`.
3. An `async fn` in a trait is used through generics without a `Send` bound on the returned future.

## Checklist

- [ ] No blocking calls on async worker threads.
- [ ] No std lock guards held across `.await`.
- [ ] `select!` branches are cancellation-safe.
- [ ] Every network call has a timeout.
- [ ] Spawned tasks are awaited or tracked; concurrency is bounded.
- [ ] Channels are bounded.
