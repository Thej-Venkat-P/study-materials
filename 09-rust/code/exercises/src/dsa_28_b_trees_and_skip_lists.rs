//! DSA lesson 28 — B-trees and skip lists (exercises).
//!
//! The lesson is `08-dsa/28_b_trees_and_skip_lists.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_28` (from `09-rust/code`).

#![allow(unused_mut, clippy::boxed_local, clippy::ptr_arg)] // only needed while the bodies are `todo!()`

use std::collections::{BTreeMap, HashMap};

const MAX_KEYS: usize = 5;
const MIN_KEYS: usize = MAX_KEYS / 2; // for every node except the root

struct BNode<K> {
    keys: Vec<K>,
    kids: Vec<BNode<K>>, // empty in a leaf, otherwise one more than keys
}

enum Inserted<K> {
    Present,
    Done,
    Split(K, BNode<K>), // the node was too full: middle key and new right half go to the parent
}

/// A sorted set as a B-tree. (For real work use `BTreeSet`.)
pub struct BTree<K> {
    root: BNode<K>,
    len: usize,
}

impl<K: Ord> BNode<K> {
    fn is_leaf(&self) -> bool {
        self.kids.is_empty()
    }

    /// Cuts an overfull node in two and returns the middle key and the right half.
    fn split(&mut self) -> (K, BNode<K>) {
        todo!(
            "keys after the middle (and their children) go to the new node; the middle key is popped and returned"
        )
    }

    fn insert(&mut self, key: K) -> Inserted<K> {
        todo!(
            "binary_search; leaf: insert the key; otherwise insert into kids[i] and take in a Split; too many keys -> split"
        )
    }

    fn remove(&mut self, key: &K) -> bool {
        todo!(
            "leaf: remove; key in an inner node: replace it by kids[i].take_max(); then repair(i)"
        )
    }

    /// Removes and returns the largest key of this subtree.
    fn take_max(&mut self) -> K {
        if self.is_leaf() {
            return self.keys.pop().expect("no empty node below the root");
        }
        let last = self.kids.len() - 1;
        let max = self.kids[last].take_max();
        self.repair(last);
        max
    }

    /// Child `i` may have one key too few: borrow from a neighbour, or merge with one.
    fn repair(&mut self, i: usize) {
        todo!(
            "enough keys: return; borrow through the separator from the left or right neighbour if it has more than MIN_KEYS; otherwise merge"
        )
    }

    fn collect<'a>(&'a self, low: &K, high: &K, out: &mut Vec<&'a K>) {
        todo!("start at the first key >= low; visit kid i, then key i, until key >= high")
    }

    /// The number of levels, or `None` if a rule is broken.
    fn check(&self, low: Option<&K>, high: Option<&K>, is_root: bool) -> Option<usize> {
        let sorted = self.keys.is_sorted_by(|a, b| a < b)
            && low.is_none_or(|l| self.keys.first().is_none_or(|k| l < k))
            && high.is_none_or(|h| self.keys.last().is_none_or(|k| k < h));
        let filled = self.keys.len() <= MAX_KEYS && (is_root || self.keys.len() >= MIN_KEYS);
        if !sorted || !filled {
            return None;
        }
        if self.is_leaf() {
            return Some(1);
        }
        if self.kids.len() != self.keys.len() + 1 {
            return None;
        }
        let mut levels = self.kids.iter().enumerate().map(|(i, kid)| {
            let low = if i == 0 { low } else { self.keys.get(i - 1) };
            kid.check(low, self.keys.get(i).or(high), false)
        });
        let first = levels.next()??;
        levels.all(|l| l == Some(first)).then_some(first + 1)
    }
}

impl<K: Ord> Default for BTree<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> BTree<K> {
    pub fn new() -> Self {
        let root = BNode {
            keys: Vec::new(),
            kids: Vec::new(),
        };
        BTree { root, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn contains(&self, key: &K) -> bool {
        let mut node = &self.root;
        loop {
            match node.keys.binary_search(key) {
                Ok(_) => return true,
                Err(_) if node.is_leaf() => return false,
                Err(i) => node = &node.kids[i],
            }
        }
    }

    /// Adds `key`; returns `false` if it was there already.
    pub fn insert(&mut self, key: K) -> bool {
        match self.root.insert(key) {
            Inserted::Present => return false,
            Inserted::Done => {}
            Inserted::Split(middle, right) => {
                let new_root = BNode {
                    keys: vec![middle],
                    kids: Vec::new(),
                };
                let left = std::mem::replace(&mut self.root, new_root);
                self.root.kids = vec![left, right]; // the only way to get a new level
            }
        }
        self.len += 1;
        true
    }

    /// Removes `key`; returns `false` if it wasn't there.
    pub fn remove(&mut self, key: &K) -> bool {
        let removed = self.root.remove(key);
        if self.root.keys.is_empty() && !self.root.is_leaf() {
            self.root = self.root.kids.remove(0); // the only way to lose a level
        }
        self.len -= usize::from(removed);
        removed
    }

    /// All keys with `low <= key < high`, in order.
    pub fn range(&self, low: &K, high: &K) -> Vec<&K> {
        let mut out = Vec::new();
        self.root.collect(low, high, &mut out);
        out
    }

    /// Number of levels if all rules hold, otherwise `None`. For tests.
    pub fn levels(&self) -> Option<usize> {
        self.root.check(None, None, true)
    }
}

const LEVELS: usize = 16;
const END: usize = 0; // slot 0 is the head; no link points to it, so 0 can mean "end of the lane"

/// LeetCode 1206 — Design Skiplist. Equal numbers may occur several times.
pub struct Skiplist {
    nodes: Vec<(i32, Vec<usize>)>, // the number and its next node on each level
    seed: u32,
}

impl Default for Skiplist {
    fn default() -> Self {
        Self::new()
    }
}

impl Skiplist {
    pub fn new() -> Self {
        Skiplist {
            nodes: vec![(i32::MIN, vec![END; LEVELS])],
            seed: 2_463_534_242,
        }
    }

    /// Number of levels for a new node: one more for every "heads".
    fn coin_flips(&mut self) -> usize {
        self.seed ^= self.seed << 13; // xorshift
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed.trailing_ones() as usize + 1).min(LEVELS)
    }

    /// The last node before `num` on every level.
    fn before(&self, num: i32) -> [usize; LEVELS] {
        todo!(
            "from the top level down: move right while the next number is < num, then note the node and go down"
        )
    }

    pub fn search(&self, target: i32) -> bool {
        let next = self.nodes[self.before(target)[0]].1[0];
        next != END && self.nodes[next].0 == target
    }

    pub fn add(&mut self, num: i32) {
        todo!("link the new node behind the noted node on each of its levels")
    }

    /// Removes one occurrence of `num`.
    pub fn erase(&mut self, num: i32) -> bool {
        todo!("the candidate is the next node on level 0; unlink it on every level it has")
    }
}

/// LeetCode 1348 — Tweet Counts Per Frequency: range scans over a sorted map.
#[derive(Default)]
pub struct TweetCounts {
    times: HashMap<String, BTreeMap<i32, i32>>, // name -> time -> number of tweets
}

impl TweetCounts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_tweet(&mut self, tweet_name: String, time: i32) {
        todo!("one BTreeMap per name: time -> count")
    }

    pub fn get_tweet_counts_per_frequency(
        &self,
        freq: String,
        tweet_name: String,
        start_time: i32,
        end_time: i32,
    ) -> Vec<i32> {
        todo!("range(start..=end) and add each count to slot (time - start) / chunk")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn btree_sorted_input() {
        let mut t = BTree::new();
        for k in 0..1000 {
            assert!(t.insert(k));
            assert!(t.levels().is_some());
        }
        assert_eq!(t.len(), 1000);
        assert!(t.levels().unwrap() <= 7);
        for k in 0..1000 {
            assert!(t.remove(&k));
            assert!(t.levels().is_some());
        }
        assert!(t.is_empty() && !t.remove(&5));
    }

    #[test]
    fn btree_matches_btreeset() {
        let (mut t, mut expected, mut seed) = (BTree::new(), BTreeSet::new(), 42u64);
        for _ in 0..8000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = (seed >> 33) % 250;
            if (seed >> 50).is_multiple_of(2) {
                assert_eq!(t.insert(key), expected.insert(key));
            } else {
                assert_eq!(t.remove(&key), expected.remove(&key));
            }
            assert!(t.levels().is_some());
            assert_eq!(t.len(), expected.len());
            assert_eq!(t.contains(&key), expected.contains(&key));
            let (low, high) = ((seed >> 12) % 250, (seed >> 20) % 250);
            if low <= high {
                let found: Vec<_> = expected.range(low..high).collect();
                assert_eq!(t.range(&low, &high), found);
            }
        }
    }

    #[test]
    fn skiplist_cases() {
        let mut s = Skiplist::new();
        for num in [1, 2, 3] {
            s.add(num);
        }
        assert!(!s.search(0));
        s.add(4);
        assert!(s.search(1));
        assert!(!s.erase(0));
        assert!(s.erase(1));
        assert!(!s.search(1));
        s.add(4); // the same number twice
        assert!(s.erase(4) && s.search(4) && s.erase(4) && !s.search(4));
    }

    #[test]
    fn skiplist_matches_sorted_vec() {
        let (mut s, mut expected, mut seed) = (Skiplist::new(), Vec::new(), 9u64);
        for _ in 0..5000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let num = ((seed >> 33) % 100) as i32;
            let found = expected.binary_search(&num);
            assert_eq!(s.search(num), found.is_ok());
            if (seed >> 50).is_multiple_of(2) {
                s.add(num);
                expected.insert(found.unwrap_or_else(|i| i), num);
            } else {
                assert_eq!(s.erase(num), found.is_ok());
                if let Ok(i) = found {
                    expected.remove(i);
                }
            }
        }
    }

    #[test]
    fn tweet_counts_cases() {
        let mut t = TweetCounts::new();
        for time in [0, 60, 10] {
            t.record_tweet("tweet3".into(), time);
        }
        let ask = |t: &TweetCounts, freq: &str, end| {
            t.get_tweet_counts_per_frequency(freq.into(), "tweet3".into(), 0, end)
        };
        assert_eq!(ask(&t, "minute", 59), vec![2]);
        assert_eq!(ask(&t, "minute", 60), vec![2, 1]);
        t.record_tweet("tweet3".into(), 120);
        assert_eq!(ask(&t, "hour", 210), vec![4]);
    }
}
