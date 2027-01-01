//! DSA lesson 28 — B-trees and skip lists (reference solutions).
//!
//! The lesson is `08-dsa/28_b_trees_and_skip_lists.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_28` (from `09-rust/code`).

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
        let mid = self.keys.len() / 2;
        let right = BNode {
            keys: self.keys.split_off(mid + 1),
            kids: if self.is_leaf() {
                Vec::new()
            } else {
                self.kids.split_off(mid + 1)
            },
        };
        let middle = self.keys.pop().expect("an overfull node has keys");
        (middle, right)
    }

    fn insert(&mut self, key: K) -> Inserted<K> {
        let Err(i) = self.keys.binary_search(&key) else {
            return Inserted::Present;
        };
        if self.is_leaf() {
            self.keys.insert(i, key);
        } else {
            match self.kids[i].insert(key) {
                Inserted::Split(middle, right) => {
                    self.keys.insert(i, middle);
                    self.kids.insert(i + 1, right);
                }
                other => return other,
            }
        }
        if self.keys.len() <= MAX_KEYS {
            return Inserted::Done;
        }
        let (middle, right) = self.split();
        Inserted::Split(middle, right)
    }

    fn remove(&mut self, key: &K) -> bool {
        match self.keys.binary_search(key) {
            Ok(i) if self.is_leaf() => {
                self.keys.remove(i);
                true
            }
            Ok(i) => {
                self.keys[i] = self.kids[i].take_max(); // the predecessor takes its place
                self.repair(i);
                true
            }
            Err(_) if self.is_leaf() => false,
            Err(i) => {
                let removed = self.kids[i].remove(key);
                self.repair(i);
                removed
            }
        }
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
        if self.kids[i].keys.len() >= MIN_KEYS {
            return;
        }
        if i > 0 && self.kids[i - 1].keys.len() > MIN_KEYS {
            let left = &mut self.kids[i - 1];
            let (key, kid) = (
                left.keys.pop().expect("more than MIN_KEYS"),
                left.kids.pop(),
            );
            let separator = std::mem::replace(&mut self.keys[i - 1], key);
            self.kids[i].keys.insert(0, separator);
            if let Some(kid) = kid {
                self.kids[i].kids.insert(0, kid);
            }
        } else if i + 1 < self.kids.len() && self.kids[i + 1].keys.len() > MIN_KEYS {
            let right = &mut self.kids[i + 1];
            let key = right.keys.remove(0);
            let kid = (!right.is_leaf()).then(|| right.kids.remove(0));
            let separator = std::mem::replace(&mut self.keys[i], key);
            self.kids[i].keys.push(separator);
            self.kids[i].kids.extend(kid);
        } else {
            let l = i.saturating_sub(1); // merge the children l and l + 1
            let separator = self.keys.remove(l);
            let right = self.kids.remove(l + 1);
            let left = &mut self.kids[l];
            left.keys.push(separator);
            left.keys.extend(right.keys);
            left.kids.extend(right.kids);
        }
    }

    fn collect<'a>(&'a self, low: &K, high: &K, out: &mut Vec<&'a K>) {
        let start = self.keys.partition_point(|k| k < low);
        for i in start..=self.keys.len() {
            if let Some(kid) = self.kids.get(i) {
                kid.collect(low, high, out);
            }
            match self.keys.get(i) {
                Some(key) if key < high => out.push(key),
                _ => return,
            }
        }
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
        let (mut path, mut at) = ([0; LEVELS], 0);
        for level in (0..LEVELS).rev() {
            loop {
                let next = self.nodes[at].1[level];
                if next == END || self.nodes[next].0 >= num {
                    break; // too far: go down one level
                }
                at = next;
            }
            path[level] = at;
        }
        path
    }

    pub fn search(&self, target: i32) -> bool {
        let next = self.nodes[self.before(target)[0]].1[0];
        next != END && self.nodes[next].0 == target
    }

    pub fn add(&mut self, num: i32) {
        let (path, height, new) = (self.before(num), self.coin_flips(), self.nodes.len());
        let mut next = Vec::with_capacity(height);
        for (level, &at) in path.iter().enumerate().take(height) {
            next.push(self.nodes[at].1[level]);
            self.nodes[at].1[level] = new;
        }
        self.nodes.push((num, next));
    }

    /// Removes one occurrence of `num`.
    pub fn erase(&mut self, num: i32) -> bool {
        let path = self.before(num);
        let gone = self.nodes[path[0]].1[0];
        if gone == END || self.nodes[gone].0 != num {
            return false;
        }
        let next = std::mem::take(&mut self.nodes[gone].1);
        for (level, after) in next.into_iter().enumerate() {
            self.nodes[path[level]].1[level] = after;
        }
        true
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
        let times = self.times.entry(tweet_name).or_default();
        *times.entry(time).or_insert(0) += 1;
    }

    pub fn get_tweet_counts_per_frequency(
        &self,
        freq: String,
        tweet_name: String,
        start_time: i32,
        end_time: i32,
    ) -> Vec<i32> {
        let chunk = match freq.as_str() {
            "minute" => 60,
            "hour" => 3_600,
            _ => 86_400,
        };
        let mut counts = vec![0; ((end_time - start_time) / chunk + 1) as usize];
        if let Some(times) = self.times.get(&tweet_name) {
            for (time, count) in times.range(start_time..=end_time) {
                counts[((time - start_time) / chunk) as usize] += count;
            }
        }
        counts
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
