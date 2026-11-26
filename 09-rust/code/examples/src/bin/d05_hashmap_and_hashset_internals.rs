//! DS lesson 05 — HashMap and HashSet internals.
//! Run (release for honest timings): cargo run --release -p examples --bin d05_hashmap_and_hashset_internals

use std::collections::hash_map::{DefaultHasher, Entry, RandomState};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::time::Instant;

use indexmap::IndexMap;
use rustc_hash::FxHashMap;

/// A small, fast, NOT DoS-resistant hasher in the style of "Fx" hashing (multiply and rotate).
#[derive(Default)]
struct FastHasher {
    hash: u64,
}

const SEED: u64 = 0x517c_c1b7_2722_0a95;

impl FastHasher {
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(SEED);
    }
}

impl Hasher for FastHasher {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            self.add(u64::from_le_bytes(buf));
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.add(n as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
    fn finish(&self) -> u64 {
        self.hash
    }
}

type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;

/// The worst possible hasher: every key lands in the same place.
#[derive(Default)]
struct ConstantHasher;

impl Hasher for ConstantHasher {
    fn write(&mut self, _bytes: &[u8]) {}
    fn finish(&self) -> u64 {
        42
    }
}

/// Insertion-ordered map: a Vec of entries plus a HashMap from key to position.
struct InsertionMap<K, V> {
    index: HashMap<K, usize>,
    entries: Vec<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> InsertionMap<K, V> {
    fn new() -> Self {
        InsertionMap {
            index: HashMap::new(),
            entries: Vec::new(),
        }
    }
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self.index.get(&key) {
            Some(&i) => Some(std::mem::replace(&mut self.entries[i].1, value)),
            None => {
                self.index.insert(key.clone(), self.entries.len());
                self.entries.push((key, value));
                None
            }
        }
    }
    fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }
    fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn ms<F: FnOnce()>(f: F) -> f64 {
    let t = Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}

fn main() {
    println!("== 1. capacity as the table grows ==");
    let mut m: HashMap<u32, u32> = HashMap::new();
    let mut caps = vec![(0usize, m.capacity())];
    for i in 0..500u32 {
        m.insert(i, i);
        if m.capacity() != caps.last().unwrap().1 {
            caps.push((m.len(), m.capacity()));
        }
    }
    println!("  (len when it grew, new capacity): {caps:?}");
    for i in 10..500u32 {
        m.remove(&i);
    }
    println!(
        "  after removing 490 items: len = {}, capacity = {}",
        m.len(),
        m.capacity()
    );
    m.shrink_to_fit();
    println!(
        "  after shrink_to_fit:      len = {}, capacity = {}",
        m.len(),
        m.capacity()
    );

    println!("\n== 2. what can be a key ==");
    let mut visited: HashSet<(i32, i32)> = HashSet::new();
    visited.insert((0, 0));
    println!(
        "  tuple key (0, 0) present: {}, (0, 1): {}",
        visited.contains(&(0, 0)),
        visited.contains(&(0, 1))
    );
    let mut by_point: HashMap<Point, &str> = HashMap::new();
    by_point.insert(Point { x: 1, y: 2 }, "home");
    println!(
        "  derive(Hash, Eq) struct key: {:?}",
        by_point.get(&Point { x: 1, y: 2 })
    );
    let mut by_counts: HashMap<[u8; 3], &str> = HashMap::new();
    by_counts.insert([1, 0, 2], "array key");
    println!("  array key: {:?}", by_counts.get(&[1, 0, 2]));
    let mut names: HashMap<String, i32> = HashMap::new();
    names.insert("ada".to_string(), 36);
    println!("  String key looked up with a &str: {:?}", names.get("ada"));
    let mut by_vec: HashMap<Vec<i32>, i32> = HashMap::new();
    by_vec.insert(vec![1, 2], 3);
    println!("  Vec<i32> key: {:?}", by_vec.get(&vec![1, 2]));

    println!("\n== 3. hashing: random seeds, deterministic per hasher ==");
    let (r1, r2) = (RandomState::new(), RandomState::new());
    println!(
        "  same key, two RandomStates give the same hash? {}",
        r1.hash_one("key") == r2.hash_one("key")
    );
    println!(
        "  same key, same RandomState gives the same hash? {}",
        r1.hash_one("key") == r1.hash_one("key")
    );
    let mut h1 = DefaultHasher::new();
    "key".hash(&mut h1);
    let mut h2 = DefaultHasher::new();
    "key".hash(&mut h2);
    println!(
        "  two DefaultHasher::new() agree (fixed keys)? {}",
        h1.finish() == h2.finish()
    );

    println!("\n== 4. default SipHash vs a custom fast hasher (machine-dependent) ==");
    let n = 1_000_000u64;
    let mut sum_default = 0u64;
    let mut sum_fast = 0u64;
    let mut sum_fx = 0u64;
    let t_default = ms(|| {
        let mut m: HashMap<u64, u64> = HashMap::new();
        for i in 0..n {
            m.insert(i, i * 2);
        }
        for i in 0..n {
            sum_default += m[&i];
        }
    });
    let t_fast = ms(|| {
        let mut m: FastMap<u64, u64> = FastMap::default();
        for i in 0..n {
            m.insert(i, i * 2);
        }
        for i in 0..n {
            sum_fast += m[&i];
        }
    });
    let t_fx = ms(|| {
        let mut m: FxHashMap<u64, u64> = FxHashMap::default();
        for i in 0..n {
            m.insert(i, i * 2);
        }
        for i in 0..n {
            sum_fx += m[&i];
        }
    });
    let mut sum_ix = 0u64;
    let t_ix = ms(|| {
        let mut m: IndexMap<u64, u64> = IndexMap::new();
        for i in 0..n {
            m.insert(i, i * 2);
        }
        for i in 0..n {
            sum_ix += m[&i];
        }
    });
    let agree = [sum_fast, sum_fx, sum_ix].iter().all(|&x| x == sum_default);
    println!("  {n} inserts + lookups, sums agree: {agree}");
    println!("  std default (SipHash 1-3) {t_default:>7.1} ms");
    println!("  std + our FastHasher      {t_fast:>7.1} ms");
    println!("  rustc_hash::FxHashMap     {t_fx:>7.1} ms");
    println!("  indexmap::IndexMap        {t_ix:>7.1} ms (SipHash, keeps insertion order)");

    println!("\n== 5. a hasher is only as good as its spread ==");
    for &k in &[1000u64, 2000, 4000] {
        let t = ms(|| {
            let mut m: HashMap<u64, u64, BuildHasherDefault<ConstantHasher>> = HashMap::default();
            for i in 0..k {
                m.insert(i, i);
            }
        });
        println!(
            "  constant hash, {k:>4} keys: {t:>7.2} ms  (doubling the keys ~ quadruples the time)"
        );
    }
    let spaced = 200_000u64;
    let t_sip = ms(|| {
        let mut m: HashMap<u64, u64> = HashMap::new();
        for i in 0..spaced {
            m.insert(i << 12, i);
        }
    });
    let t_fx = ms(|| {
        let mut m: FastMap<u64, u64> = FastMap::default();
        for i in 0..spaced {
            m.insert(i << 12, i);
        }
    });
    let t_fx2 = ms(|| {
        let mut m: FxHashMap<u64, u64> = FxHashMap::default();
        for i in 0..spaced {
            m.insert(i << 12, i);
        }
    });
    println!(
        "  keys spaced 4096 apart ({spaced}): SipHash {t_sip:.1} ms | FastHasher {t_fx:.1} ms | FxHashMap {t_fx2:.1} ms"
    );

    println!("\n== 6. the entry API ==");
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut pairs: Vec<_> = counts.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("  word counts (sorted by count, then word): {pairs:?}");
    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    for w in ["apple", "bee", "ant", "cat", "bat", "avocado"] {
        groups.entry(w.chars().next().unwrap()).or_default().push(w);
    }
    println!(
        "  grouped by first letter, 'a': {:?}, 'b': {:?}",
        groups[&'a'], groups[&'b']
    );
    let mut stock: HashMap<&str, i32> = HashMap::new();
    stock.entry("apple").and_modify(|n| *n += 5).or_insert(10);
    stock.entry("apple").and_modify(|n| *n += 5).or_insert(10);
    println!("  and_modify(+5).or_insert(10) twice: {:?}", stock["apple"]);
    let mut cache: HashMap<u32, u64> = HashMap::new();
    let v = *cache.entry(7).or_insert_with(|| (1..=7u64).product());
    println!("  or_insert_with computes lazily: 7! = {v}");
    match cache.entry(7) {
        Entry::Occupied(e) => println!("  Entry::Occupied holds {}", e.get()),
        Entry::Vacant(_) => println!("  vacant"),
    }
    println!(
        "  insert returns the old value: {:?} then {:?}",
        stock.insert("pear", 1),
        stock.insert("pear", 2)
    );

    println!("\n== 7. sets ==");
    let a: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = [3, 4, 5].into_iter().collect();
    let sorted = |it: &mut dyn Iterator<Item = &i32>| {
        let mut v: Vec<i32> = it.copied().collect();
        v.sort();
        v
    };
    println!("  union        {:?}", sorted(&mut a.union(&b)));
    println!("  intersection {:?}", sorted(&mut a.intersection(&b)));
    println!("  difference   {:?}", sorted(&mut a.difference(&b)));
    println!(
        "  symmetric    {:?}",
        sorted(&mut a.symmetric_difference(&b))
    );
    let mut seen = HashSet::new();
    println!(
        "  insert returns bool: {} {}",
        seen.insert(9),
        seen.insert(9)
    );

    println!("\n== 8. order: sort keys, or keep an insertion index ==");
    let mut im: InsertionMap<&str, i32> = InsertionMap::new();
    for (k, v) in [("zebra", 1), ("apple", 2), ("mango", 3), ("apple", 4)] {
        im.insert(k, v);
    }
    println!("  InsertionMap iter: {:?}", im.iter().collect::<Vec<_>>());
    println!("  InsertionMap get(apple) = {:?}", im.get(&"apple"));
    let mut ix: IndexMap<&str, i32> = IndexMap::new();
    for (k, v) in [("zebra", 1), ("apple", 2), ("mango", 3), ("apple", 4)] {
        ix.insert(k, v);
    }
    println!(
        "  indexmap::IndexMap iter: {:?}",
        ix.iter().collect::<Vec<_>>()
    );
    println!("  IndexMap get_index(1) = {:?}", ix.get_index(1));
    let removed = ix.shift_remove("zebra");
    println!(
        "  shift_remove(\"zebra\") = {removed:?}, keys now {:?}",
        ix.keys().collect::<Vec<_>>()
    );
    let mut keys: Vec<_> = counts.keys().copied().collect();
    keys.sort();
    println!("  HashMap keys, sorted: {keys:?}");
}
