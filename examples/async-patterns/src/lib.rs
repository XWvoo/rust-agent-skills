//! Patterns from the `rust-async-tokio` skill, compiled and tested.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::sync::{Semaphore, mpsc, watch};
use tokio::task::JoinSet;

/// CPU-heavy work goes to the blocking pool, not the async workers.
///
/// # Errors
///
/// Fails if the blocking task panics.
pub async fn checksum(bytes: Vec<u8>) -> Result<u64> {
    tokio::task::spawn_blocking(move || {
        bytes.iter().fold(0u64, |acc, b| {
            acc.wrapping_mul(31).wrapping_add(u64::from(*b))
        })
    })
    .await
    .context("checksum task panicked")
}

/// Run `jobs` with at most `limit` in flight, collecting every result.
///
/// Uses a `JoinSet` so no task is fire-and-forget, and a `Semaphore` so
/// unbounded input can't spawn unbounded work.
///
/// # Errors
///
/// Fails if any job panics.
pub async fn process_all(jobs: Vec<u64>, limit: usize) -> Result<Vec<u64>> {
    let permits = Arc::new(Semaphore::new(limit));
    let mut set = JoinSet::new();
    for job in jobs {
        let permit = Arc::clone(&permits).acquire_owned().await?;
        set.spawn(async move {
            let _permit = permit; // released when the task ends
            tokio::time::sleep(Duration::from_millis(10)).await;
            job * 2
        });
    }
    let mut out = Vec::new();
    while let Some(res) = set.join_next().await {
        out.push(res.context("job panicked")?);
    }
    out.sort_unstable();
    Ok(out)
}

/// A std `Mutex` is fine in async code as long as the guard is dropped
/// before the next `.await`.
pub async fn next_id(counter: &Arc<Mutex<u64>>) -> u64 {
    let id = {
        let mut n = counter
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *n += 1;
        *n
    }; // guard dropped here
    tokio::task::yield_now().await;
    id
}

/// Every external call gets a deadline.
///
/// # Errors
///
/// Fails with a clear message if `fut` takes longer than `limit`.
pub async fn with_deadline<T>(limit: Duration, fut: impl Future<Output = T>) -> Result<T> {
    tokio::time::timeout(limit, fut)
        .await
        .with_context(|| format!("timed out after {limit:?}"))
}

/// A worker loop with graceful shutdown. `recv()` is cancellation-safe, so
/// it is fine as a `select!` branch.
pub async fn worker(mut rx: mpsc::Receiver<u64>, mut shutdown: watch::Receiver<bool>) -> u64 {
    let mut total = 0;
    loop {
        tokio::select! {
            msg = rx.recv() => match msg {
                Some(n) => total += n,
                None => break,
            },
            _ = shutdown.changed() => break,
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn checksum_runs_off_the_runtime() -> Result<()> {
        assert_eq!(checksum(vec![1, 2, 3]).await?, (31 + 2) * 31 + 3);
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn processes_everything_with_bounded_concurrency() -> Result<()> {
        let out = process_all((1..=20).collect(), 4).await?;
        assert_eq!(out, (1..=20).map(|n| n * 2).collect::<Vec<_>>());
        Ok(())
    }

    #[tokio::test]
    async fn ids_are_unique_across_tasks() -> Result<()> {
        let counter = Arc::new(Mutex::new(0));
        let mut set = JoinSet::new();
        for _ in 0..50 {
            let c = Arc::clone(&counter);
            set.spawn(async move { next_id(&c).await });
        }
        let mut ids = set.join_all().await;
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 50);
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn deadline_fires_on_slow_work() {
        let slow = tokio::time::sleep(Duration::from_secs(60));
        let err = with_deadline(Duration::from_secs(1), slow)
            .await
            .expect_err("too slow");
        assert!(err.to_string().contains("timed out"));
    }

    #[tokio::test]
    async fn worker_stops_on_shutdown() -> Result<()> {
        let (tx, rx) = mpsc::channel(8);
        let (stop_tx, stop_rx) = watch::channel(false);
        let handle = tokio::spawn(worker(rx, stop_rx));
        tx.send(5).await?;
        tx.send(7).await?;
        tokio::task::yield_now().await;
        // Give the worker a moment to drain, then stop it.
        tokio::time::sleep(Duration::from_millis(20)).await;
        stop_tx.send(true)?;
        assert_eq!(handle.await?, 12);
        Ok(())
    }
}
