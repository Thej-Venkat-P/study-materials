//! DSA lesson 41 — Probabilistic data structures (exercises).
//!
//! The lesson is `08-dsa/41_probabilistic_data_structures.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_41` (from `09-rust/code`).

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
        todo!("set the bit of every place: word p / 64, bit p % 64")
    }

    pub fn contains<T: Hash>(&self, item: &T) -> bool {
        todo!("true only if the bits of all places are 1")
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
        todo!(
            "a free place in one of the two buckets? Otherwise swap with a fingerprint there, and carry that one to its other bucket, at most MAX_KICKS times; on failure undo all swaps"
        )
    }

    pub fn contains<T: Hash>(&self, item: &T) -> bool {
        let (mark, bucket) = self.mark_and_bucket(item);
        self.buckets[bucket].contains(&mark)
            || self.buckets[self.other(bucket, mark)].contains(&mark)
    }

    /// Only for items that were really inserted.
    pub fn remove<T: Hash>(&mut self, item: &T) -> bool {
        todo!("replace one copy of the fingerprint by 0, in one of the two buckets")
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
        todo!("one counter per row; the row number is the seed")
    }

    pub fn count<T: Hash>(&self, item: &T) -> u32 {
        todo!("the smallest of the counters")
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
        todo!("first p bits = register; rank of the rest = leading zeros + 1; keep the maximum")
    }

    /// Afterwards `self` has seen everything that either of the two has seen.
    pub fn merge(&mut self, other: &HyperLogLog) {
        todo!("the larger value for each register")
    }

    pub fn count(&self) -> f64 {
        todo!("alpha * m * m / sum of 2^-register; for few items m * ln(m / empty registers)")
    }
}

impl Solution {
    /// LeetCode 229 — Majority Element II: two counters (Misra–Gries), then a second pass.
    pub fn majority_element(nums: Vec<i32>) -> Vec<i32> {
        todo!("two counters; a third number reduces both; afterwards count the candidates exactly")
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
