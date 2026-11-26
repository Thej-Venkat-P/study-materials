//! DS lesson 07 — Stacks, queues and deques.
//! Run: cargo run -p examples --bin d07_stacks_queues_and_deques

use std::collections::VecDeque;
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

/// Balanced brackets with a stack of expected closers.
fn balanced(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            _ => {
                if stack.pop() != Some(c) {
                    return false;
                }
            }
        }
    }
    stack.is_empty()
}

/// Days until a warmer temperature, with a monotonic stack of indices.
fn daily_temperatures(t: &[i32]) -> Vec<i32> {
    let mut answer = vec![0; t.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, &x) in t.iter().enumerate() {
        while let Some(&j) = stack.last() {
            if t[j] >= x {
                break;
            }
            answer[j] = (i - j) as i32;
            stack.pop();
        }
        stack.push(i);
    }
    answer
}

/// Sliding-window maximum with a monotonic deque of indices.
fn window_max(nums: &[i32], k: usize) -> Vec<i32> {
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::new();
    for i in 0..nums.len() {
        while dq.back().is_some_and(|&j| nums[j] <= nums[i]) {
            dq.pop_back();
        }
        dq.push_back(i);
        if dq.front().is_some_and(|&j| j + k <= i) {
            dq.pop_front();
        }
        if i + 1 >= k {
            out.push(nums[dq[0]]);
        }
    }
    out
}

fn main() {
    println!("== 1. Vec as a stack ==");
    let mut stack: Vec<i32> = Vec::new();
    for x in [10, 20, 30] {
        stack.push(x);
    }
    println!("  stack = {stack:?}, peek = {:?}", stack.last());
    println!(
        "  pop = {:?}, then {:?}, {:?}, {:?}",
        stack.pop(),
        stack.pop(),
        stack.pop(),
        stack.pop()
    );
    for s in ["([]{})", "([)]", "((", ""] {
        println!("  balanced({s:?}) = {}", balanced(s));
    }

    println!("== 2. VecDeque is a ring buffer ==");
    let mut dq: VecDeque<i32> = VecDeque::with_capacity(8);
    for x in 1..=3 {
        dq.push_back(x);
    }
    println!(
        "  after push_back 1,2,3: {dq:?}, as_slices = {:?}",
        dq.as_slices()
    );
    dq.push_front(0);
    dq.push_front(-1);
    println!(
        "  after push_front 0,-1: {dq:?}, as_slices = {:?}",
        dq.as_slices()
    );
    println!(
        "  dq[0] = {}, dq[4] = {}, front = {:?}, back = {:?}",
        dq[0],
        dq[4],
        dq.front(),
        dq.back()
    );
    dq.make_contiguous();
    println!("  after make_contiguous: as_slices = {:?}", dq.as_slices());
    println!(
        "  pop_front = {:?}, pop_back = {:?}",
        dq.pop_front(),
        dq.pop_back()
    );
    dq.rotate_left(1);
    println!("  after rotate_left(1): {dq:?}");
    let v: Vec<i32> = dq.into_iter().collect();
    println!("  into a Vec: {v:?}");

    println!("== 3. BFS with a queue ==");
    let graph: Vec<Vec<usize>> = vec![vec![1, 2], vec![3], vec![3, 4], vec![5], vec![5], vec![]];
    let mut dist = vec![usize::MAX; graph.len()];
    let mut queue = VecDeque::from([0usize]);
    dist[0] = 0;
    while let Some(u) = queue.pop_front() {
        for &v in &graph[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }
    println!("  distances from 0 = {dist:?}");

    println!("== 4. monotonic stack: next warmer day ==");
    let temps = [73, 74, 75, 71, 69, 72, 76, 73];
    println!("  temps  = {temps:?}");
    println!("  answer = {:?}", daily_temperatures(&temps));

    println!("== 5. monotonic deque: sliding-window maximum ==");
    let nums = [1, 3, -1, -3, 5, 3, 6, 7];
    println!("  nums = {nums:?}, k = 3");
    println!("  max  = {:?}", window_max(&nums, 3));

    println!("== 6. a queue from two stacks ==");
    let (mut input, mut output): (Vec<i32>, Vec<i32>) = (Vec::new(), Vec::new());
    for x in [1, 2, 3] {
        input.push(x);
    }
    while let Some(x) = input.pop() {
        output.push(x);
    }
    println!("  input emptied into output: {output:?} (oldest on top)");
    println!("  dequeue: {:?}, {:?}", output.pop(), output.pop());

    println!("== 7. thread-safe queues ==");
    let (tx, rx) = mpsc::channel::<u64>();
    let producers: Vec<_> = (0..3u64)
        .map(|id| {
            let tx = tx.clone();
            thread::spawn(move || {
                for i in 1..=100 {
                    tx.send(id * 1000 + i).unwrap();
                }
            })
        })
        .collect();
    drop(tx); // the receiver ends when every sender is gone
    let (count, sum) = rx.iter().fold((0, 0), |(c, s), x| (c + 1, s + x));
    for p in producers {
        p.join().unwrap();
    }
    println!("  mpsc channel: {count} messages, sum = {sum}");

    let (stx, srx) = mpsc::sync_channel::<u32>(2); // at most 2 queued: send blocks when full
    let producer = thread::spawn(move || (1..=6).for_each(|i| stx.send(i).unwrap()));
    let received: Vec<u32> = srx.iter().collect();
    producer.join().unwrap();
    println!("  bounded channel (capacity 2): {received:?}");

    let shared = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
    let consumer = {
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            let (lock, cv) = &*shared;
            let mut total = 0;
            loop {
                let mut q = cv
                    .wait_while(lock.lock().unwrap(), |q| q.is_empty())
                    .unwrap();
                match q.pop_front().unwrap() {
                    Some(x) => total += x,
                    None => return total, // None is the "no more work" signal
                }
            }
        })
    };
    {
        let (lock, cv) = &*shared;
        for x in 1..=10 {
            lock.lock().unwrap().push_back(Some(x));
            cv.notify_one();
        }
        lock.lock().unwrap().push_back(None);
        cv.notify_one();
    }
    println!(
        "  Mutex<VecDeque> + Condvar worker total = {}",
        consumer.join().unwrap()
    );
}
