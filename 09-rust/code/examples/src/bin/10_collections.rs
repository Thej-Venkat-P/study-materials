//! Lesson 10 example — Vec, String (UTF-8), HashMap and its entry API, other collections.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 10_collections

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    println!("== 1. Vec<T>: a growable list ==");
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);
    let mut w = vec![1, 2, 3]; // the vec! macro builds one from literals
    w.extend([4, 5]);
    println!("  v = {v:?}, w = {w:?}, len = {}", w.len());
    println!("  v[1] = {}", v[1]);
    println!("  v.get(7) = {:?} (get returns an Option)", v.get(7));
    println!("  pop = {:?}, now {v:?}", v.pop());
    v.insert(0, 5);
    v.remove(1);
    println!("  after insert(0, 5) and remove(1): {v:?}");
    println!("  slice w[1..3] = {:?}", &w[1..3]);

    println!("== 2. three ways to loop over a Vec ==");
    let mut nums = vec![1, 2, 3];
    for n in &nums {
        print!("  read {n}");
    }
    println!();
    for n in &mut nums {
        *n *= 10; // n is &mut i32
    }
    println!("  after &mut loop: {nums:?}");
    let mut total = 0;
    for n in nums {
        total += n; // by value: `nums` is moved into the loop
    }
    println!("  total = {total} (nums is gone)");

    println!("== 3. String is UTF-8 bytes: len() counts bytes ==");
    let s = String::from("héllo");
    println!(
        "  s = {s}, len() = {} bytes, chars = {}",
        s.len(),
        s.chars().count()
    );
    println!("  bytes: {:?}", s.bytes().collect::<Vec<u8>>());
    for (i, c) in s.char_indices() {
        print!("  [{i}]={c}");
    }
    println!();
    println!("  &s[0..1] = {:?}, &s[1..3] = {:?}", &s[0..1], &s[1..3]);
    println!("  nth char: {:?}", s.chars().nth(1));
    let mut text = String::new();
    text.push_str("rust");
    text.push('!');
    let both = format!("{text} and {s}");
    println!("  {both}");
    println!(
        "  upper = {}, contains(\"ll\") = {}",
        s.to_uppercase(),
        s.contains("ll")
    );
    println!("  split: {:?}", "a,b,,c".split(',').collect::<Vec<_>>());

    println!("== 4. HashMap<K, V> ==");
    let mut ages: HashMap<String, u32> = HashMap::new();
    ages.insert(String::from("asha"), 30);
    ages.insert(String::from("ben"), 25);
    let old = ages.insert(String::from("asha"), 31); // replaces, returns the old value
    println!(
        "  insert returned {old:?}; asha = {:?}, zed = {:?}",
        ages.get("asha"),
        ages.get("zed")
    );
    println!(
        "  contains_key(ben) = {}, len = {}",
        ages.contains_key("ben"),
        ages.len()
    );
    let mut keys: Vec<&String> = ages.keys().collect();
    keys.sort(); // HashMap order is unspecified: sort before printing
    println!("  keys (sorted) = {keys:?}");

    println!("== 5. the entry API: count words ==");
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut pairs: Vec<(&str, i32)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("  {pairs:?}");
    let mut groups: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for word in ["fig", "apple", "kiwi", "pear", "plum", "date"] {
        groups.entry(word.len()).or_default().push(word);
    }
    println!("  grouped by length: {groups:?}");

    println!("== 6. other collections ==");
    let unique: HashSet<i32> = [3, 1, 3, 2, 1].into_iter().collect();
    let mut sorted_unique: Vec<_> = unique.iter().copied().collect();
    sorted_unique.sort();
    println!(
        "  HashSet of [3,1,3,2,1] -> {sorted_unique:?} ({} items)",
        unique.len()
    );
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("first");
    queue.push_back("second");
    queue.push_front("zeroth");
    println!(
        "  VecDeque pop_front = {:?}, then {queue:?}",
        queue.pop_front()
    );
    let mut heap = BinaryHeap::from([5, 1, 8, 3]);
    println!(
        "  BinaryHeap (max-heap) pops {:?}, then {:?}",
        heap.pop(),
        heap.pop()
    );
    let mut min_heap = BinaryHeap::new();
    for x in [5, 1, 8, 3] {
        min_heap.push(Reverse(x));
    }
    println!(
        "  min-heap via Reverse pops {:?}",
        min_heap.pop().map(|Reverse(x)| x)
    );
}
