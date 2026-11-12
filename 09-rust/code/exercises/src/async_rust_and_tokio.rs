//! Advanced lesson 02 — Async Rust and Tokio (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises async_rust_and_tokio`. Tests use short real sleeps.
//!
//! Imports you will want (add them when you need them): `std::time::Duration`,
//! `tokio::time::{sleep, timeout}`, `tokio::sync::Semaphore`,
//! `tokio::net::{TcpListener, TcpStream}`, `tokio::io::{AsyncReadExt, AsyncWriteExt}`.

/// Exercise 1: wait `ms` milliseconds, then return `n * 2`.
pub async fn slow_double(n: u32, ms: u64) -> u32 {
    todo!("await tokio::time::sleep(Duration::from_millis(ms)), then return n * 2")
}

/// Exercise 2: run `slow_double(id, 20)` for every id as its own task, concurrently,
/// and return the results in the order of `ids`.
pub async fn double_all(ids: Vec<u32>) -> Vec<u32> {
    todo!("tokio::spawn one task per id, keep the JoinHandles, then await them in order")
}

/// Exercise 3: race two sleeps; return "a" or "b" for whichever finishes first.
pub async fn first_of(a_ms: u64, b_ms: u64) -> &'static str {
    todo!("tokio::select! over two sleeps")
}

/// Exercise 4: run `slow_double(n, work_ms)` but give up after `limit_ms`.
pub async fn double_with_limit(n: u32, work_ms: u64, limit_ms: u64) -> Option<u32> {
    todo!("wrap the work in tokio::time::timeout and turn the Result into an Option")
}

/// Exercise 5: start an echo server on 127.0.0.1 (any free port), connect to it, send
/// `message`, and return what came back.
pub async fn echo_roundtrip(message: &str) -> String {
    todo!(
        "bind 127.0.0.1:0, spawn an accept-and-echo task, connect, write, shutdown, read_to_string"
    )
}

/// Exercise 6: start `tasks` tasks that each hold a semaphore permit for ~10 ms. Return
/// the largest number of tasks that were inside the critical section at the same time.
pub async fn max_concurrency(tasks: usize, limit: usize) -> usize {
    todo!("a Semaphore with `limit` permits, an AtomicUsize for 'now inside' and one for the peak")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[tokio::test]
    async fn slow_double_works() {
        assert_eq!(slow_double(21, 1).await, 42);
        assert_eq!(slow_double(0, 0).await, 0);
    }

    #[tokio::test]
    async fn double_all_keeps_order_and_runs_concurrently() {
        let start = Instant::now();
        let out = double_all((1..=10).collect()).await;
        assert_eq!(out, vec![2, 4, 6, 8, 10, 12, 14, 16, 18, 20]);
        // ten 20 ms sleeps one after another would take 200 ms or more
        assert!(start.elapsed() < std::time::Duration::from_millis(150));
        assert!(double_all(vec![]).await.is_empty());
    }

    #[tokio::test]
    async fn first_of_picks_the_faster() {
        assert_eq!(first_of(5, 300).await, "a");
        assert_eq!(first_of(300, 5).await, "b");
    }

    #[tokio::test]
    async fn limit_is_enforced() {
        assert_eq!(double_with_limit(4, 5, 500).await, Some(8));
        assert_eq!(double_with_limit(4, 500, 10).await, None);
    }

    #[tokio::test]
    async fn echo_returns_the_message() {
        assert_eq!(echo_roundtrip("hello").await, "hello");
        assert_eq!(echo_roundtrip("").await, "");
    }

    #[tokio::test]
    async fn semaphore_caps_concurrency() {
        assert_eq!(max_concurrency(8, 3).await, 3);
        assert_eq!(max_concurrency(8, 1).await, 1);
        assert_eq!(max_concurrency(2, 5).await, 2);
    }
}
