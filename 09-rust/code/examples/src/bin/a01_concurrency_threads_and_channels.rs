//! Advanced lesson 01 example — threads, scoped threads, channels, Arc<Mutex>,
//! RwLock and atomics. Every printed result is deterministic: we join (or sort)
//! before printing, because the order in which threads run is not guaranteed.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a01_concurrency_threads_and_channels

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    println!("== 1. spawn and join ==");
    let handle = thread::spawn(|| (1..=10).sum::<u32>());
    let total = handle.join().unwrap();
    println!("  worker returned {total}");

    println!("== 2. move closures ==");
    let words = ["alpha", "beta", "gamma"];
    let handle = thread::spawn(move || words.len());
    println!("  the thread counted {} words", handle.join().unwrap());

    println!("== 3. a panic in a thread is a Result in the parent ==");
    let handle = thread::spawn(|| {
        if true {
            panic!("worker failed");
        }
        5
    });
    println!("  join().is_err() = {}", handle.join().is_err());

    println!("== 4. scoped threads borrow local data ==");
    let data = [1, 2, 3, 4, 5, 6, 7, 8];
    let (left, right) = data.split_at(4);
    let (a, b) = thread::scope(|s| {
        let ha = s.spawn(|| left.iter().sum::<i32>());
        let hb = s.spawn(|| right.iter().sum::<i32>());
        (ha.join().unwrap(), hb.join().unwrap())
    });
    println!(
        "  halves sum to {a} and {b}; data is still ours: {}",
        data.len()
    );

    println!("== 5. channels ==");
    let (tx, rx) = mpsc::channel();
    let mut senders = Vec::new();
    for id in 0..3 {
        let tx = tx.clone();
        senders.push(thread::spawn(move || {
            tx.send((id, id * id)).unwrap();
        }));
    }
    drop(tx); // the original sender; without this the receiver never finishes
    for s in senders {
        s.join().unwrap();
    }
    let mut got: Vec<(i32, i32)> = rx.iter().collect(); // ends when every sender is gone
    got.sort();
    println!("  received (sorted): {got:?}");

    println!("== 6. Arc<Mutex<T>> ==");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "  8 threads x 1000 increments = {}",
        *counter.lock().unwrap()
    );
    println!(
        "  strong count after join = {}",
        Arc::strong_count(&counter)
    );

    println!("== 7. RwLock: many readers or one writer ==");
    let config = Arc::new(RwLock::new(HashMap::from([("mode", "fast")])));
    {
        let r1 = config.read().unwrap();
        let r2 = config.read().unwrap(); // two readers at once is fine
        println!("  two readers see {} and {}", r1["mode"], r2["mode"]);
    }
    config.write().unwrap().insert("mode", "safe");
    println!("  after the write: {}", config.read().unwrap()["mode"]);

    println!("== 8. atomics ==");
    let hits = Arc::new(AtomicUsize::new(0));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let hits = Arc::clone(&hits);
            thread::spawn(move || {
                for _ in 0..500 {
                    hits.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("  4 threads x 500 = {}", hits.load(Ordering::SeqCst));

    println!("== 9. a poisoned mutex ==");
    let lock = Arc::new(Mutex::new(1));
    let lock2 = Arc::clone(&lock);
    let _ = thread::spawn(move || {
        let _guard = lock2.lock().unwrap();
        panic!("died while holding the lock");
    })
    .join();
    println!("  is_poisoned = {}", lock.is_poisoned());
    let value = lock.lock().unwrap_or_else(|e| e.into_inner());
    println!("  recovered value = {}", *value);
}
