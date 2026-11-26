//! DS lesson 05 — HashMap and HashSet internals (reference solutions).

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hash, Hasher};

pub struct Solution;

impl Solution {
    /// LeetCode 350 — Intersection of Two Arrays II: each value as often as it appears in both.
    /// The order of the result is unspecified.
    pub fn intersect(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for n in nums1 {
            *counts.entry(n).or_insert(0) += 1;
        }
        let mut out = Vec::new();
        for n in nums2 {
            if let Some(c) = counts.get_mut(&n).filter(|c| **c > 0) {
                *c -= 1;
                out.push(n);
            }
        }
        out
    }

    /// LeetCode 128 — Longest Consecutive Sequence, in O(n) with a `HashSet`.
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let set: HashSet<i32> = nums.into_iter().collect();
        let mut best = 0;
        for &n in &set {
            // Only start counting at the beginning of a run.
            if n.checked_sub(1).is_none_or(|p| !set.contains(&p)) {
                let mut len = 1;
                let mut cur = n;
                while let Some(next) = cur.checked_add(1) {
                    if set.contains(&next) {
                        cur = next;
                        len += 1;
                    } else {
                        break;
                    }
                }
                best = best.max(len);
            }
        }
        best
    }

    /// LeetCode 560 — Subarray Sum Equals K: the number of contiguous subarrays summing to `k`.
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        let mut seen: HashMap<i64, i32> = HashMap::new();
        seen.insert(0, 1); // the empty prefix
        let (mut prefix, mut count) = (0i64, 0);
        for n in nums {
            prefix += n as i64;
            if let Some(&c) = seen.get(&(prefix - k as i64)) {
                count += c;
            }
            *seen.entry(prefix).or_insert(0) += 1;
        }
        count
    }

    /// LeetCode 347 — Top K Frequent Elements (any order).
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for n in nums {
            *counts.entry(n).or_insert(0) += 1;
        }
        let mut pairs: Vec<(i32, usize)> = counts.into_iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        pairs.into_iter().take(k as usize).map(|(n, _)| n).collect()
    }
}

/// FNV-1a, 64 bit: start from the offset basis; for each byte, xor it in, then multiply by the
/// prime (wrapping). Small and fast, but NOT resistant to hash-flooding attacks.
pub struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Fnv1a(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv1a {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// A `HashMap` that uses `Fnv1a` instead of the default SipHash.
pub type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv1a>>;

/// A map that remembers the order in which keys were first inserted
/// (like Python's `dict`, or the `indexmap` crate).
pub struct InsertionOrderMap<K, V> {
    index: HashMap<K, usize>,
    entries: Vec<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> InsertionOrderMap<K, V> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        InsertionOrderMap {
            index: HashMap::new(),
            entries: Vec::new(),
        }
    }

    /// Insert or update. Returns the old value. Updating a key keeps its original position.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self.index.get(&key) {
            Some(&i) => Some(std::mem::replace(&mut self.entries[i].1, value)),
            None => {
                self.index.insert(key.clone(), self.entries.len());
                self.entries.push((key, value));
                None
            }
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The keys in insertion order.
    pub fn keys(&self) -> Vec<&K> {
        self.entries.iter().map(|(k, _)| k).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersect_cases() {
        let mut got = Solution::intersect(vec![1, 2, 2, 1], vec![2, 2]);
        got.sort();
        assert_eq!(got, vec![2, 2]);
        let mut got = Solution::intersect(vec![4, 9, 5], vec![9, 4, 9, 8, 4]);
        got.sort();
        assert_eq!(got, vec![4, 9]);
        assert!(Solution::intersect(vec![], vec![1]).is_empty());
        assert!(Solution::intersect(vec![1], vec![2]).is_empty());
    }

    #[test]
    fn longest_consecutive_cases() {
        assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
        assert_eq!(
            Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
            9
        );
        assert_eq!(Solution::longest_consecutive(vec![]), 0);
        assert_eq!(Solution::longest_consecutive(vec![5, 5, 5]), 1);
        assert_eq!(
            Solution::longest_consecutive(vec![i32::MAX, i32::MAX - 1]),
            2
        );
        assert_eq!(
            Solution::longest_consecutive(vec![i32::MIN, i32::MIN + 1]),
            2
        );
    }

    #[test]
    fn subarray_sum_cases() {
        assert_eq!(Solution::subarray_sum(vec![1, 1, 1], 2), 2);
        assert_eq!(Solution::subarray_sum(vec![1, 2, 3], 3), 2);
        assert_eq!(Solution::subarray_sum(vec![1, -1, 0], 0), 3);
        assert_eq!(Solution::subarray_sum(vec![], 0), 0);
        assert_eq!(Solution::subarray_sum(vec![i32::MAX, 1, -1], i32::MAX), 2);
    }

    #[test]
    fn top_k_cases() {
        let mut got = Solution::top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2);
        got.sort();
        assert_eq!(got, vec![1, 2]);
        assert_eq!(Solution::top_k_frequent(vec![1], 1), vec![1]);
        let mut got = Solution::top_k_frequent(vec![4, 4, 4, 4, 5, 5, 6, 7, 7, 7], 3);
        got.sort();
        assert_eq!(got, vec![4, 5, 7]);
    }

    #[test]
    fn fnv_hasher_matches_reference_vectors() {
        let hash = |bytes: &[u8]| {
            let mut h = Fnv1a::default();
            h.write(bytes);
            h.finish()
        };
        assert_eq!(hash(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(hash(b"foobar"), 0x8594_4171_f739_67e8);
        // Writing in pieces gives the same result as writing at once.
        let mut h = Fnv1a::default();
        h.write(b"foo");
        h.write(b"bar");
        assert_eq!(h.finish(), hash(b"foobar"));
        // And it works as the hasher of a HashMap.
        let mut m: FnvMap<&str, i32> = FnvMap::default();
        for w in ["a", "b", "a", "c", "a"] {
            *m.entry(w).or_insert(0) += 1;
        }
        assert_eq!(m["a"], 3);
        assert_eq!(m.len(), 3);
    }

    #[test]
    fn insertion_order_map_cases() {
        let mut m = InsertionOrderMap::new();
        assert!(m.is_empty());
        assert_eq!(m.insert("zebra", 1), None);
        assert_eq!(m.insert("apple", 2), None);
        assert_eq!(m.insert("mango", 3), None);
        assert_eq!(m.insert("apple", 20), Some(2)); // update keeps the position
        assert_eq!(m.keys(), vec![&"zebra", &"apple", &"mango"]);
        assert_eq!(m.get(&"apple"), Some(&20));
        assert_eq!(m.get(&"kiwi"), None);
        assert_eq!(m.len(), 3);
    }
}
