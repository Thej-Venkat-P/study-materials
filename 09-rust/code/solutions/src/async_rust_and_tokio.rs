//! Advanced lesson 02 — Async Rust and Tokio (solutions). Tests use short real sleeps and
//! never depend on timing for correctness beyond "much shorter" versus "much longer".

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

/// Exercise 1: wait `ms` milliseconds, then return `n * 2`.
pub async fn slow_double(n: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    n * 2
}

/// Exercise 2: run `slow_double(id, 20)` for every id as its own task, concurrently,
/// and return the results in the order of `ids`.
pub async fn double_all(ids: Vec<u32>) -> Vec<u32> {
    let handles: Vec<_> = ids
        .into_iter()
        .map(|id| tokio::spawn(slow_double(id, 20)))
        .collect();
    let mut out = Vec::new();
    for h in handles {
        out.push(h.await.unwrap());
    }
    out
}

/// Exercise 3: race two sleeps; return "a" or "b" for whichever finishes first.
pub async fn first_of(a_ms: u64, b_ms: u64) -> &'static str {
    tokio::select! {
        _ = sleep(Duration::from_millis(a_ms)) => "a",
        _ = sleep(Duration::from_millis(b_ms)) => "b",
    }
}

/// Exercise 4: run `slow_double(n, work_ms)` but give up after `limit_ms`.
pub async fn double_with_limit(n: u32, work_ms: u64, limit_ms: u64) -> Option<u32> {
    timeout(Duration::from_millis(limit_ms), slow_double(n, work_ms))
        .await
        .ok()
}

/// Exercise 5: start an echo server on 127.0.0.1 (any free port), connect to it, send
/// `message`, and return what came back.
pub async fn echo_roundtrip(message: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buf = [0u8; 64];
        loop {
            let n = stream.read(&mut buf).await.unwrap();
            if n == 0 {
                break;
            }
            stream.write_all(&buf[..n]).await.unwrap();
        }
    });
    let mut client = TcpStream::connect(addr).await.unwrap();
    client.write_all(message.as_bytes()).await.unwrap();
    client.shutdown().await.unwrap();
    let mut reply = String::new();
    client.read_to_string(&mut reply).await.unwrap();
    server.await.unwrap();
    reply
}

/// Exercise 6: start `tasks` tasks that each hold a semaphore permit for ~10 ms. Return
/// the largest number of tasks that were inside the critical section at the same time.
pub async fn max_concurrency(tasks: usize, limit: usize) -> usize {
    let gate = Arc::new(Semaphore::new(limit));
    let now = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..tasks)
        .map(|_| {
            let (gate, now, peak) = (gate.clone(), now.clone(), peak.clone());
            tokio::spawn(async move {
                let _permit = gate.acquire().await.unwrap();
                let inside = now.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(inside, Ordering::SeqCst);
                sleep(Duration::from_millis(10)).await;
                now.fetch_sub(1, Ordering::SeqCst);
            })
        })
        .collect();
    for h in handles {
        h.await.unwrap();
    }
    peak.load(Ordering::SeqCst)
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
