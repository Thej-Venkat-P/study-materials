//! Advanced lesson 02 example — futures and polling, async/await, tasks, join!/select!,
//! timeouts, blocking the executor, and a TCP echo server that talks to itself on
//! 127.0.0.1 (port chosen by the OS). Every printed line is deterministic, and the
//! program exits by itself.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a02_async_rust_and_tokio

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc};
use tokio::time::{sleep, timeout};

/// A hand-written future: it needs `n` polls before it is ready.
struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 == 0 {
            Poll::Ready("liftoff")
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref(); // "poll me again soon"
            Poll::Pending
        }
    }
}

async fn slow_double(n: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    n * 2
}

/// Serve one client: echo every byte back until the client closes its side.
async fn echo(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 64];
    loop {
        let n = stream.read(&mut buf).await?;
        if n == 0 {
            return Ok(()); // the client closed: end of stream
        }
        stream.write_all(&buf[..n]).await?;
    }
}

#[tokio::main]
async fn main() {
    println!("== 1. a future is a state machine you poll ==");
    let mut cx = Context::from_waker(Waker::noop());
    let mut fut = Box::pin(Countdown(2));
    for attempt in 1..=3 {
        match fut.as_mut().poll(&mut cx) {
            Poll::Pending => println!("  poll {attempt}: Pending"),
            Poll::Ready(v) => println!("  poll {attempt}: Ready({v})"),
        }
    }

    println!("== 2. async fn is lazy until awaited ==");
    let pending = slow_double(21, 1);
    println!("  future created, nothing has run yet");
    println!("  awaited: {}", pending.await);

    println!("== 3. tasks run concurrently ==");
    let start = Instant::now();
    let handles: Vec<_> = (1..=3).map(|i| tokio::spawn(slow_double(i, 30))).collect();
    let mut results = Vec::new();
    for h in handles {
        results.push(h.await.unwrap());
    }
    println!("  results {results:?}");
    println!(
        "  3 sleeps of 30 ms took under 90 ms: {}",
        start.elapsed() < Duration::from_millis(90)
    );

    println!("== 4. join! waits for all, select! takes the first ==");
    let (a, b) = tokio::join!(slow_double(1, 10), slow_double(2, 20));
    println!("  join! gave ({a}, {b})");
    let winner = tokio::select! {
        v = slow_double(1, 10) => format!("fast branch won with {v}"),
        v = slow_double(2, 300) => format!("slow branch won with {v}"),
    };
    println!("  {winner}");

    println!("== 5. timeouts ==");
    let quick = timeout(Duration::from_millis(200), slow_double(5, 5)).await;
    println!("  quick work: {quick:?}");
    let slow = timeout(Duration::from_millis(20), slow_double(5, 500)).await;
    println!("  slow work timed out: {}", slow.is_err());

    println!("== 6. a panic in a task is a Result in the parent ==");
    let boom = tokio::spawn(async {
        if true {
            panic!("task failed");
        }
        1
    });
    println!(
        "  join error is a panic: {}",
        boom.await.unwrap_err().is_panic()
    );

    println!("== 7. blocking the executor ==");
    // A current-thread runtime has ONE thread, so blocking it stalls every task.
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (blocked, offloaded) = std::thread::spawn(move || {
        rt.block_on(async {
            let t = Instant::now();
            let blocker = tokio::spawn(async { std::thread::sleep(Duration::from_millis(60)) });
            sleep(Duration::from_millis(5)).await; // wants to wake after 5 ms...
            let late = t.elapsed() >= Duration::from_millis(60);
            blocker.await.unwrap();

            let t = Instant::now();
            let blocker =
                tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(60)));
            sleep(Duration::from_millis(5)).await;
            let on_time = t.elapsed() < Duration::from_millis(60);
            blocker.await.unwrap();
            (late, on_time)
        })
    })
    .join()
    .unwrap();
    println!("  std sleep in a task delayed our 5 ms timer past 60 ms: {blocked}");
    println!("  spawn_blocking left the timer on time: {offloaded}");

    println!("== 8. channels and a semaphore ==");
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let producer = tokio::spawn(async move {
        for i in 1..=4 {
            tx.send(i * i).await.unwrap(); // waits when the buffer (2) is full
        }
    });
    let mut got = Vec::new();
    while let Some(v) = rx.recv().await {
        got.push(v);
    }
    producer.await.unwrap();
    println!("  received {got:?}");
    let gate = std::sync::Arc::new(Semaphore::new(2));
    println!("  permits available: {}", gate.available_permits());
    let permit = gate.clone().acquire_owned().await.unwrap();
    println!("  after one acquire: {}", gate.available_permits());
    drop(permit);
    println!("  after release: {}", gate.available_permits());

    println!("== 9. a TCP echo server talking to itself ==");
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap(); // :0 = any free port
    let addr = listener.local_addr().unwrap();
    println!("  server is on 127.0.0.1: {}", addr.ip().is_loopback());
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        echo(stream).await.unwrap();
    });
    let mut client = TcpStream::connect(addr).await.unwrap();
    client.write_all(b"hello, async world").await.unwrap();
    client.shutdown().await.unwrap(); // tell the server we are done writing
    let mut reply = String::new();
    client.read_to_string(&mut reply).await.unwrap();
    server.await.unwrap();
    println!("  echoed back: {reply:?}");
}
