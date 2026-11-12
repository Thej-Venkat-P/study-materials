//! Intermediate lesson 05 example — the Iterator trait, iter/iter_mut/into_iter, adapters,
//! consumers, laziness and a custom iterator.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i05_iterators

use std::collections::HashMap;

/// Your own iterator: implement `next`, get every adapter for free.
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

fn main() {
    println!("== 1. the Iterator trait: a next() that returns Some or None ==");
    let v = [10, 20, 30];
    let mut it = v.iter();
    println!(
        "  {:?} {:?} {:?} {:?}",
        it.next(),
        it.next(),
        it.next(),
        it.next()
    );

    println!("== 2. iter, iter_mut, into_iter ==");
    let mut nums = vec![1, 2, 3];
    for n in nums.iter() {
        print!("  read {n}");
    }
    println!();
    for n in nums.iter_mut() {
        *n *= 10;
    }
    println!("  after iter_mut: {nums:?}");
    let total: i32 = nums.into_iter().sum(); // consumes the vector
    println!("  into_iter + sum = {total}");

    println!("== 3. adapters ==");
    let data = [1, 2, 3, 4, 5, 6];
    let doubled: Vec<i32> = data.iter().map(|x| x * 2).collect();
    let evens: Vec<&i32> = data.iter().filter(|x| *x % 2 == 0).collect();
    println!("  map:    {doubled:?}");
    println!("  filter: {evens:?}");
    for (i, c) in "abc".chars().enumerate() {
        print!("  {i}:{c}");
    }
    println!();
    let names = ["Ann", "Bo"];
    let ages = [31, 27];
    let pairs: Vec<(&str, i32)> = names.iter().copied().zip(ages.iter().copied()).collect();
    println!("  zip:    {pairs:?}");
    println!(
        "  skip/take: {:?}",
        data.iter().skip(1).take(3).collect::<Vec<_>>()
    );
    println!("  chain:  {:?}", (1..3).chain(10..12).collect::<Vec<_>>());
    println!(
        "  rev:    {:?}",
        data.iter().rev().take(2).collect::<Vec<_>>()
    );
    let words = ["hi there", "good day"];
    let flat: Vec<&str> = words.iter().flat_map(|s| s.split(' ')).collect();
    println!("  flat_map: {flat:?}");
    println!(
        "  windows(3): {:?}",
        data.windows(3)
            .map(|w| w.iter().sum::<i32>())
            .collect::<Vec<_>>()
    );
    println!("  chunks(4):  {:?}", data.chunks(4).collect::<Vec<_>>());

    println!("== 4. consumers ==");
    println!("  sum     = {}", data.iter().sum::<i32>());
    println!("  count   = {}", data.iter().filter(|&&x| x > 2).count());
    println!(
        "  fold    = {}",
        data.iter()
            .fold(String::new(), |acc, x| format!("{acc}{x}"))
    );
    println!(
        "  any/all = {} / {}",
        data.iter().any(|&x| x > 5),
        data.iter().all(|&x| x > 1)
    );
    println!("  find    = {:?}", data.iter().find(|&&x| x * x > 10));
    println!("  position = {:?}", data.iter().position(|&x| x == 4));
    println!(
        "  max     = {:?}, min_by_key(|x| (x-4).abs()) = {:?}",
        data.iter().max(),
        data.iter().min_by_key(|&&x| (x - 4i32).abs())
    );
    let text: String = ["a", "b", "c"].into_iter().collect();
    let lens: HashMap<&str, usize> = ["one", "three"].iter().map(|s| (*s, s.len())).collect();
    let parsed: Result<Vec<i32>, _> = "1 2 x".split(' ').map(|s| s.parse::<i32>()).collect();
    let good: Result<Vec<i32>, std::num::ParseIntError> =
        "1 2 3".split(' ').map(|s| s.parse::<i32>()).collect();
    println!(
        "  collect into String: {text:?}, into HashMap: {} entries",
        lens.len()
    );
    println!(
        "  collect into Result: {good:?} / is_err = {}",
        parsed.is_err()
    );

    println!("== 5. laziness ==");
    let lazy = data.iter().map(|x| {
        println!("    (mapping {x})");
        x * 2
    });
    println!("  built the chain; nothing has run yet");
    let first_two: Vec<i32> = lazy.take(2).collect();
    println!("  take(2) ran the closure only twice: {first_two:?}");
    let squares_of_odds: Vec<u64> = (1u64..)
        .filter(|n| n % 2 == 1)
        .map(|n| n * n)
        .take(4)
        .collect();
    println!("  an infinite range is fine: {squares_of_odds:?}");

    println!("== 6. a custom iterator ==");
    println!(
        "  Countdown(3): {:?}",
        Countdown { n: 3 }.collect::<Vec<_>>()
    );
    let s: u32 = Countdown { n: 5 }
        .zip(Countdown { n: 5 }.skip(1))
        .map(|(a, b)| a * b)
        .sum();
    println!("  adapters work on it too: sum of neighbour products = {s}");
    for n in (Countdown { n: 3 }) {
        print!("  T-{n}");
    }
    println!();

    println!("== 7. loop versus chain ==");
    let mut looped = 0;
    for n in 1..=100 {
        if n % 3 == 0 {
            looped += n * n;
        }
    }
    let chained: i32 = (1..=100).filter(|n| n % 3 == 0).map(|n| n * n).sum();
    println!(
        "  same answer: {looped} == {chained}: {}",
        looped == chained
    );
}
