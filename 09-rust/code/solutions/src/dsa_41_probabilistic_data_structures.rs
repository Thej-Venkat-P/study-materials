//! DSA lesson 41 — Probabilistic data structures (reference solutions).
//!
//! The lesson is `08-dsa/41_probabilistic_data_structures.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_41` (from `09-rust/code`).

use std::hash::{DefaultHasher, Hash, Hasher};

pub struct Solution;

/// 64 bits that look random. Another seed gives another hash function.
pub fn hash64<T: Hash>(item: &T, seed: u64) -> u64 {
    let mut hasher = DefaultHasher::new(); // fixed start state, unlike the hasher of a `HashMap`
    seed.hash(&mut hasher);
    item.hash(&mut hasher);
    hasher.finish()
}

/// "Certainly not" or "probably yes", with about 1.44 · log2(1/error) bits per item.
pub struct BloomFilter {
    words: Vec<u64>,
    bits: u64,
    hashes: u64,
}

impl BloomFilter {
    pub fn new(items: usize, error: f64) -> Self {
        let ln2 = std::f64::consts::LN_2;
        let bits = (-(items as f64) * error.ln() / (ln2 * ln2)).ceil().max(1.0);
        let hashes = (bits / items as f64 * ln2).round().max(1.0) as u64;
        let words = vec![0; bits as usize / 64 + 1];
        BloomFilter {
            words,
            bits: bits as u64,
            hashes,
        }
    }

    /// The places of an item: start at a, then take steps of length b.
    fn places<T: Hash>(&self, item: &T) -> impl Iterator<Item = usize> + use<T> {
        let h = hash64(item, 0);
        let (a, b, bits) = (h >> 32, (h & 0xFFFF_FFFF) | 1, self.bits);
        (0..self.hashes).map(move |i| ((a + i * b) % bits) as usize)
    }

    pub fn insert<T: Hash>(&mut self, item: &T) {
        for p in self.places(item) {
            self.words[p / 64] |= 1 << (p % 64);
        }
    }

    pub fn contains<T: Hash>(&self, item: &T) -> bool {
        self.places(item)
            .all(|p| self.words[p / 64] >> (p % 64) & 1 == 1)
    }
}

const SLOTS: usize = 4;
const MAX_KICKS: u64 = 500;

/// Stores a 16-bit fingerprint of each item in one of two buckets, so items can be removed again.
pub struct CuckooFilter {
    buckets: Vec<[u16; SLOTS]>, // 0 = free place
}

impl CuckooFilter {
    /// `buckets` must be a power of two.
    pub fn new(buckets: usize) -> Self {
        assert!(buckets.is_power_of_two());
        CuckooFilter {
            buckets: vec![[0; SLOTS]; buckets],
        }
    }

    /// Fingerprint (never 0) and first bucket of an item.
    fn mark_and_bucket<T: Hash>(&self, item: &T) -> (u16, usize) {
        let h = hash64(item, 0);
        let bucket = (h >> 32) as usize & (self.buckets.len() - 1);
        ((h % 65_535) as u16 + 1, bucket)
    }

    /// The other bucket of a fingerprint; calling it twice leads back.
    fn other(&self, bucket: usize, mark: u16) -> usize {
        bucket ^ (hash64(&mark, 7) as usize & (self.buckets.len() - 1))
    }

    fn replace(&mut self, bucket: usize, old: u16, new: u16) -> bool {
        match self.buckets[bucket].iter().position(|&m| m == old) {
            Some(slot) => {
                self.buckets[bucket][slot] = new;
                true
            }
            None => false,
        }
    }

    /// Returns false if the table is too full; then nothing has changed.
    pub fn insert<T: Hash>(&mut self, item: &T) -> bool {
        let (mut mark, mut bucket) = self.mark_and_bucket(item);
        if self.replace(bucket, 0, mark) || self.replace(self.other(bucket, mark), 0, mark) {
            return true;
        }
        let mut moves = Vec::new();
        for kick in 0..MAX_KICKS {
            let slot = hash64(&(mark, kick), 11) as usize % SLOTS; // "random" place to throw out
            std::mem::swap(&mut mark, &mut self.buckets[bucket][slot]);
            moves.push((bucket, slot));
            bucket = self.other(bucket, mark);
            if self.replace(bucket, 0, mark) {
                return true;
            }
        }
        for (bucket, slot) in moves.into_iter().rev() {
            std::mem::swap(&mut mark, &mut self.buckets[bucket][slot]); // take everything back
        }
        false
    }

    pub fn contains<T: Hash>(&self, item: &T) -> bool {
        let (mark, bucket) = self.mark_and_bucket(item);
        self.buckets[bucket].contains(&mark)
            || self.buckets[self.other(bucket, mark)].contains(&mark)
    }

    /// Only for items that were really inserted.
    pub fn remove<T: Hash>(&mut self, item: &T) -> bool {
        let (mark, bucket) = self.mark_and_bucket(item);
        self.replace(bucket, mark, 0) || self.replace(self.other(bucket, mark), mark, 0)
    }
}

/// Counts that are never too low.
pub struct CountMin {
    width: usize,
    rows: Vec<Vec<u32>>,
}

impl CountMin {
    pub fn new(width: usize, depth: usize) -> Self {
        CountMin {
            width,
            rows: vec![vec![0; width]; depth],
        }
    }

    pub fn add<T: Hash>(&mut self, item: &T) {
        for (seed, row) in self.rows.iter_mut().enumerate() {
            let place = (hash64(item, seed as u64) % self.width as u64) as usize;
            row[place] = row[place].saturating_add(1);
        }
    }

    pub fn count<T: Hash>(&self, item: &T) -> u32 {
        let counters = self.rows.iter().enumerate();
        counters
            .map(|(seed, row)| row[(hash64(item, seed as u64) % self.width as u64) as usize])
            .min()
            .unwrap_or(0)
    }
}

/// Estimates the number of different items with 2^p small registers.
#[derive(Clone, PartialEq, Debug)]
pub struct HyperLogLog {
    p: u32,
    registers: Vec<u8>,
}

impl HyperLogLog {
    /// `p` from 7 to 16; the typical error is 1.04 / √(2^p).
    pub fn new(p: u32) -> Self {
        assert!((7..=16).contains(&p));
        HyperLogLog {
            p,
            registers: vec![0; 1 << p],
        }
    }

    pub fn insert<T: Hash>(&mut self, item: &T) {
        let h = hash64(item, 0);
        let place = (h >> (64 - self.p)) as usize; // the first p bits
        let rest = h << self.p | 1 << (self.p - 1); // the added 1 stops the count at the end
        let rank = rest.leading_zeros() as u8 + 1;
        self.registers[place] = self.registers[place].max(rank);
    }

    /// Afterwards `self` has seen everything that either of the two has seen.
    pub fn merge(&mut self, other: &HyperLogLog) {
        assert_eq!(self.p, other.p);
        for (mine, &theirs) in self.registers.iter_mut().zip(&other.registers) {
            *mine = theirs.max(*mine);
        }
    }

    pub fn count(&self) -> f64 {
        let m = self.registers.len() as f64;
        let sum: f64 = self.registers.iter().map(|&r| 0.5f64.powi(r.into())).sum();
        let raw = 0.7213 / (1.0 + 1.079 / m) * m * m / sum;
        let empty = self.registers.iter().filter(|&&r| r == 0).count() as f64;
        if raw <= 2.5 * m && empty > 0.0 {
            m * (m / empty).ln() // few items: count the empty registers instead
        } else {
            raw
        }
    }
}

impl Solution {
    /// LeetCode 229 — Majority Element II: two counters (Misra–Gries), then a second pass.
    pub fn majority_element(nums: Vec<i32>) -> Vec<i32> {
        let mut kept: Vec<(i32, usize)> = Vec::with_capacity(2);
        for &x in &nums {
            if let Some(entry) = kept.iter_mut().find(|entry| entry.0 == x) {
                entry.1 += 1;
            } else if kept.len() < 2 {
                kept.push((x, 1));
            } else {
                kept.iter_mut().for_each(|entry| entry.1 -= 1); // three different numbers cancel
                kept.retain(|entry| entry.1 > 0);
            }
        }
        let often = |x: i32| nums.iter().filter(|&&y| y == x).count() > nums.len() / 3;
        kept.into_iter()
            .map(|(x, _)| x)
            .filter(|&x| often(x))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    /// A tiny random number generator, so that the tests need no crate.
    struct Rng(u64);
    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            self.0 = self.0.wrapping_add(1);
            hash64(&self.0, 99) % n
        }
    }

    #[test]
    fn bloom_never_forgets_and_keeps_its_error() {
        let mut bloom = BloomFilter::new(5_000, 0.01);
        (0..5_000u32).for_each(|x| bloom.insert(&x));
        assert!((0..5_000u32).all(|x| bloom.contains(&x)));
        let wrong = (5_000..55_000u32).filter(|x| bloom.contains(x)).count();
        assert!((300..=750).contains(&wrong), "{wrong} of 50,000");
    }

    #[test]
    fn cuckoo_agrees_with_a_map_of_counts() {
        let (mut rng, mut filter) = (Rng(1), CuckooFilter::new(256));
        let mut truth: HashMap<u64, u32> = HashMap::new();
        for _ in 0..20_000 {
            let item = rng.below(600);
            let count = truth.entry(item).or_insert(0);
            if *count > 0 && rng.below(10) < 6 {
                assert!(filter.remove(&item));
                *count -= 1;
            } else if filter.insert(&item) {
                *count += 1;
            }
        }
        assert!(truth.iter().all(|(x, &c)| c == 0 || filter.contains(x)));
    }

    #[test]
    fn cuckoo_gets_nearly_full_and_loses_nobody() {
        let mut filter = CuckooFilter::new(256);
        let n = (0..).take_while(|x: &u64| filter.insert(x)).count() as u64;
        assert!(n > 256 * 4 * 9 / 10, "only {n}");
        assert!((0..n).all(|x| filter.contains(&x)));
    }

    #[test]
    fn count_min_is_never_too_low() {
        let (mut rng, mut sketch) = (Rng(2), CountMin::new(500, 4));
        let mut truth: HashMap<u64, u32> = HashMap::new();
        for _ in 0..20_000 {
            let limit = rng.below(3_000) + 1;
            let item = rng.below(limit);
            sketch.add(&item);
            *truth.entry(item).or_insert(0) += 1;
        }
        assert!(truth.iter().all(|(x, &c)| sketch.count(x) >= c));
        let limit = (std::f64::consts::E * 20_000.0 / 500.0) as u32;
        let bad = truth.iter().filter(|&(x, &c)| sketch.count(x) > c + limit);
        assert!(bad.count() * 50 <= truth.len()); // allowed: e^-4, less than 2 %
    }

    #[test]
    fn hyperloglog_counts_different_items() {
        let (mut rng, mut sketch) = (Rng(3), HyperLogLog::new(12));
        let mut truth = HashSet::new();
        assert_eq!(sketch.count(), 0.0);
        for step in 1..=200_000u32 {
            let item = rng.below(60_000);
            sketch.insert(&item);
            truth.insert(item);
            if [100, 2_000, 20_000, 200_000].contains(&step) {
                let error = sketch.count() / truth.len() as f64 - 1.0;
                assert!(error.abs() < 0.07, "step {step}: {error}");
            }
        }
    }

    #[test]
    fn merging_equals_one_sketch_for_both() {
        let (mut a, mut b) = (HyperLogLog::new(10), HyperLogLog::new(10));
        let mut both = HyperLogLog::new(10);
        for x in 0..9_000u32 {
            if x < 6_000 {
                a.insert(&x);
            }
            if x >= 4_000 {
                b.insert(&x);
            }
            both.insert(&x);
        }
        a.merge(&b);
        assert_eq!(a, both);
    }

    #[test]
    fn majority_element_against_counting() {
        let mut rng = Rng(4);
        for _ in 0..500 {
            let n = rng.below(25) + 1;
            let nums: Vec<i32> = (0..n).map(|_| rng.below(5) as i32).collect();
            let often = |x: &i32| nums.iter().filter(|&y| y == x).count() > nums.len() / 3;
            let expected: Vec<i32> = (0..5).filter(often).collect();
            let mut found = Solution::majority_element(nums);
            found.sort_unstable();
            assert_eq!(found, expected);
        }
    }
}
