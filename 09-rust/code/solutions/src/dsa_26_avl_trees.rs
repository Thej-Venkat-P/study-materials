//! DSA lesson 26 — AVL trees (reference solutions).
//!
//! The lesson is `08-dsa/26_avl_trees.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_26` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cmp::{Ordering, Reverse};

pub struct Solution;

type Link<K> = Option<Box<Node<K>>>;

struct Node<K> {
    key: K,
    left: Link<K>,
    right: Link<K>,
    height: i32,
    size: usize,
}

fn height<K>(link: &Link<K>) -> i32 {
    link.as_ref().map_or(0, |n| n.height)
}

fn size<K>(link: &Link<K>) -> usize {
    link.as_ref().map_or(0, |n| n.size)
}

impl<K> Node<K> {
    fn new(key: K) -> Box<Self> {
        Box::new(Node {
            key,
            left: None,
            right: None,
            height: 1,
            size: 1,
        })
    }

    /// Recomputes height and size from the two children.
    fn refresh(&mut self) {
        self.height = 1 + height(&self.left).max(height(&self.right));
        self.size = 1 + size(&self.left) + size(&self.right);
    }

    /// Height of the left subtree minus height of the right subtree.
    fn balance(&self) -> i32 {
        height(&self.left) - height(&self.right)
    }
}

/// The left child moves up, `y` moves down to its right.
fn rotate_right<K>(mut y: Box<Node<K>>) -> Box<Node<K>> {
    let mut x = y.left.take().expect("a right rotation needs a left child");
    y.left = x.right.take(); // the middle subtree changes its parent
    y.refresh(); // y first: it is now below x
    x.right = Some(y);
    x.refresh();
    x
}

/// The right child moves up, `x` moves down to its left.
fn rotate_left<K>(mut x: Box<Node<K>>) -> Box<Node<K>> {
    let mut y = x.right.take().expect("a left rotation needs a right child");
    x.right = y.left.take();
    x.refresh();
    y.left = Some(x);
    y.refresh();
    y
}

/// Repairs one node whose subtrees are AVL trees; returns the new top of this subtree.
fn rebalance<K>(mut node: Box<Node<K>>) -> Box<Node<K>> {
    node.refresh();
    if node.balance() > 1 {
        if let Some(left) = node.left.take_if(|l| l.balance() < 0) {
            node.left = Some(rotate_left(left)); // case LR: first make it LL
        }
        return rotate_right(node);
    }
    if node.balance() < -1 {
        if let Some(right) = node.right.take_if(|r| r.balance() > 0) {
            node.right = Some(rotate_right(right)); // case RL: first make it RR
        }
        return rotate_left(node);
    }
    node
}

/// Returns the new subtree and whether the key was new.
fn insert_at<K: Ord>(link: Link<K>, key: K) -> (Box<Node<K>>, bool) {
    let Some(mut node) = link else {
        return (Node::new(key), true);
    };
    let added = match key.cmp(&node.key) {
        Ordering::Equal => return (node, false),
        Ordering::Less => {
            let (child, added) = insert_at(node.left.take(), key);
            node.left = Some(child);
            added
        }
        Ordering::Greater => {
            let (child, added) = insert_at(node.right.take(), key);
            node.right = Some(child);
            added
        }
    };
    (rebalance(node), added)
}

/// Cuts the smallest key out of a subtree: (what is left of it, that key).
fn take_min<K>(mut node: Box<Node<K>>) -> (Link<K>, K) {
    match node.left.take() {
        None => (node.right, node.key),
        Some(left) => {
            let (rest, min) = take_min(left);
            node.left = rest;
            (Some(rebalance(node)), min)
        }
    }
}

/// Returns the new subtree and whether the key was there.
fn remove_at<K: Ord>(link: Link<K>, key: &K) -> (Link<K>, bool) {
    let Some(mut node) = link else {
        return (None, false);
    };
    let removed = match key.cmp(&node.key) {
        Ordering::Less => {
            let (child, removed) = remove_at(node.left.take(), key);
            node.left = child;
            removed
        }
        Ordering::Greater => {
            let (child, removed) = remove_at(node.right.take(), key);
            node.right = child;
            removed
        }
        Ordering::Equal => match (node.left.take(), node.right.take()) {
            (None, other) | (other, None) => return (other, true),
            (left, Some(right)) => {
                let (rest, successor) = take_min(right);
                node.key = successor;
                node.left = left;
                node.right = rest;
                true
            }
        },
    };
    (Some(rebalance(node)), removed)
}

/// An ordered set with rank and k-th smallest: an AVL tree with subtree sizes.
pub struct AvlTree<K> {
    root: Link<K>,
}

impl<K: Ord> Default for AvlTree<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> AvlTree<K> {
    pub fn new() -> Self {
        AvlTree { root: None }
    }

    pub fn len(&self) -> usize {
        size(&self.root)
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Number of levels.
    pub fn height(&self) -> usize {
        height(&self.root) as usize
    }

    /// Adds `key`; returns `false` if it was there already.
    pub fn insert(&mut self, key: K) -> bool {
        let (root, added) = insert_at(self.root.take(), key);
        self.root = Some(root);
        added
    }

    /// Removes `key`; returns `false` if it wasn't there.
    pub fn remove(&mut self, key: &K) -> bool {
        let (root, removed) = remove_at(self.root.take(), key);
        self.root = root;
        removed
    }

    pub fn contains(&self, key: &K) -> bool {
        let mut link = &self.root;
        while let Some(node) = link {
            link = match key.cmp(&node.key) {
                Ordering::Equal => return true,
                Ordering::Less => &node.left,
                Ordering::Greater => &node.right,
            };
        }
        false
    }

    /// The k-th smallest key, counted from 0.
    pub fn kth(&self, mut k: usize) -> Option<&K> {
        let mut link = &self.root;
        while let Some(node) = link {
            let smaller = size(&node.left);
            link = match k.cmp(&smaller) {
                Ordering::Equal => return Some(&node.key),
                Ordering::Less => &node.left,
                Ordering::Greater => {
                    k -= smaller + 1; // skip the left subtree and this node
                    &node.right
                }
            };
        }
        None
    }

    /// How many keys are smaller than `key` (which needn't be in the tree).
    pub fn rank(&self, key: &K) -> usize {
        let (mut link, mut smaller) = (&self.root, 0);
        while let Some(node) = link {
            if node.key < *key {
                smaller += size(&node.left) + 1;
                link = &node.right;
            } else {
                link = &node.left;
            }
        }
        smaller
    }

    /// Checks order, heights, sizes and balance of every node. For tests.
    pub fn is_valid(&self) -> bool {
        fn ok<K: Ord>(link: &Link<K>, low: Option<&K>, high: Option<&K>) -> bool {
            let Some(n) = link else { return true };
            low.is_none_or(|l| *l < n.key)
                && high.is_none_or(|h| n.key < *h)
                && ok(&n.left, low, Some(&n.key))
                && ok(&n.right, Some(&n.key), high)
                && n.height == 1 + height(&n.left).max(height(&n.right))
                && n.size == 1 + size(&n.left) + size(&n.right)
                && n.balance().abs() <= 1
        }
        ok(&self.root, None, None)
    }
}

/// LeetCode 2102 — Sequentially Ordinal Rank Tracker: the i-th call of `get` wants the i-th best.
pub struct SORTracker {
    places: AvlTree<(Reverse<i32>, String)>, // high score first, then the name
    calls: usize,
}

impl Default for SORTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl SORTracker {
    pub fn new() -> Self {
        SORTracker {
            places: AvlTree::new(),
            calls: 0,
        }
    }

    pub fn add(&mut self, name: String, score: i32) {
        self.places.insert((Reverse(score), name));
    }

    pub fn get(&mut self) -> String {
        self.calls += 1;
        let place = self.places.kth(self.calls - 1);
        place.map_or(String::new(), |(_, name)| name.clone())
    }
}

impl Solution {
    /// LeetCode 327 — Count of Range Sum: how many subarray sums lie in `lower..=upper`?
    pub fn count_range_sum(nums: Vec<i32>, lower: i32, upper: i32) -> i32 {
        let (lower, upper) = (lower as i64, upper as i64);
        let mut seen = AvlTree::new(); // the prefix sums so far; the index makes equal sums distinct
        seen.insert((0i64, 0usize));
        let (mut prefix, mut count) = (0i64, 0);
        for (i, &x) in nums.iter().enumerate() {
            prefix += x as i64;
            // earlier sums p with lower <= prefix - p <= upper
            let below = seen.rank(&(prefix - upper, 0));
            let up_to = seen.rank(&(prefix - lower + 1, 0));
            count += up_to - below;
            seen.insert((prefix, i + 1));
        }
        count as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn avl_sorted_input_stays_low() {
        let mut t = AvlTree::new();
        for k in 1..=1000 {
            assert!(t.insert(k));
            assert!(t.is_valid());
        }
        assert_eq!((t.len(), t.height()), (1000, 10));
        assert!(!t.insert(500)); // already there
        assert!(t.contains(&500) && !t.contains(&0));
    }

    #[test]
    fn avl_four_cases() {
        for keys in [[30, 20, 10], [10, 20, 30], [30, 10, 20], [10, 30, 20]] {
            let mut t = AvlTree::new();
            for k in keys {
                t.insert(k);
            }
            assert!(t.is_valid());
            assert_eq!(t.height(), 2);
        }
    }

    #[test]
    fn avl_matches_btreeset() {
        let (mut t, mut expected, mut seed) = (AvlTree::new(), BTreeSet::new(), 42u64);
        for _ in 0..5000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = (seed >> 33) % 200;
            if (seed >> 50).is_multiple_of(2) {
                assert_eq!(t.insert(key), expected.insert(key));
            } else {
                assert_eq!(t.remove(&key), expected.remove(&key));
            }
            assert!(t.is_valid());
            assert_eq!(t.len(), expected.len());
            let smaller = expected.range(..key).count();
            assert_eq!(t.rank(&key), smaller);
            assert_eq!(t.kth(smaller), expected.range(key..).next());
        }
    }

    #[test]
    fn sor_tracker_cases() {
        let mut t = SORTracker::new();
        t.add("bradford".into(), 2);
        t.add("branford".into(), 3);
        assert_eq!(t.get(), "branford");
        t.add("alps".into(), 2);
        assert_eq!(t.get(), "alps");
        t.add("orland".into(), 2);
        assert_eq!(t.get(), "bradford");
        t.add("orlando".into(), 3);
        assert_eq!(t.get(), "bradford");
        t.add("alpine".into(), 2);
        assert_eq!(t.get(), "bradford");
        assert_eq!(t.get(), "orland");
    }

    #[test]
    fn count_range_sum_cases() {
        assert_eq!(Solution::count_range_sum(vec![-2, 5, -1], -2, 2), 3);
        assert_eq!(Solution::count_range_sum(vec![0], 0, 0), 1);
        assert_eq!(Solution::count_range_sum(vec![0, 0, 0], 0, 0), 6);
        let big = vec![i32::MAX, i32::MAX, i32::MIN, -1];
        assert_eq!(Solution::count_range_sum(big, -2, 0), 3); // sums don't fit into i32
    }
}
