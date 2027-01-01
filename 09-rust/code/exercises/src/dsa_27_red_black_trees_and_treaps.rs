//! DSA lesson 27 — Red–black trees and treaps (exercises).
//!
//! The lesson is `08-dsa/27_red_black_trees_and_treaps.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_27` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures
#![allow(unused_mut, clippy::boxed_local)] // only needed while the bodies are `todo!()`

use std::cmp::Ordering;

pub struct Solution;

const NIL: usize = 0; // slot 0 stands for "no node"; it is always black

struct Node<K, V> {
    entry: Option<(K, V)>, // None only in slot 0 and in free slots
    red: bool,
    parent: usize,
    kids: [usize; 2], // 0 = left, 1 = right
}

/// A sorted map: a red–black tree whose nodes live in one `Vec`; links are indexes.
pub struct RbMap<K, V> {
    nodes: Vec<Node<K, V>>,
    free: Vec<usize>, // slots of deleted nodes, used again by the next insert
    root: usize,
}

impl<K: Ord, V> Default for RbMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> RbMap<K, V> {
    pub fn new() -> Self {
        let nil = Node {
            entry: None,
            red: false,
            parent: NIL,
            kids: [NIL; 2],
        };
        RbMap {
            nodes: vec![nil],
            free: Vec::new(),
            root: NIL,
        }
    }

    pub fn len(&self) -> usize {
        self.nodes.len() - 1 - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn key(&self, n: usize) -> &K {
        &self.nodes[n].entry.as_ref().expect("a real node").0
    }

    fn red(&self, n: usize) -> bool {
        self.nodes[n].red
    }

    fn kid(&self, n: usize, side: usize) -> usize {
        self.nodes[n].kids[side]
    }

    /// 0 if `n` is a left child, 1 if it is a right child.
    fn side_of(&self, n: usize) -> usize {
        usize::from(self.kid(self.nodes[n].parent, 1) == n)
    }

    /// The parent of `old` gets `new` as its child instead.
    fn replace(&mut self, old: usize, new: usize) {
        todo!(
            "point the parent of old (or self.root) to new, and set new's parent, even if new is NIL"
        )
    }

    /// `n` goes down to `side`; its child on the other side moves up.
    fn rotate(&mut self, n: usize, side: usize) {
        todo!(
            "up = the kid on the other side; its inner kid changes to n; up takes n's place; n becomes up's kid on `side`"
        )
    }

    /// Stores the pair; returns the old value if the key was there already.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (mut parent, mut n, mut side) = (NIL, self.root, 0);
        while n != NIL {
            side = match key.cmp(self.key(n)) {
                Ordering::Equal => return self.nodes[n].entry.replace((key, value)).map(|e| e.1),
                Ordering::Less => 0,
                Ordering::Greater => 1,
            };
            (parent, n) = (n, self.kid(n, side));
        }
        let node = Node {
            entry: Some((key, value)),
            red: true,
            parent,
            kids: [NIL; 2],
        };
        let n = match self.free.pop() {
            Some(slot) => {
                self.nodes[slot] = node;
                slot
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() - 1
            }
        };
        if parent == NIL {
            self.root = n;
        } else {
            self.nodes[parent].kids[side] = n;
        }
        self.fix_insert(n);
        None
    }

    /// `n` is red; repairs "a red node has a red child" on the way up.
    fn fix_insert(&mut self, mut n: usize) {
        todo!(
            "while the parent is red: case 1 red uncle -> recolour, go on at the grandparent; case 2 inner child -> rotate the parent; case 3 -> recolour, rotate the grandparent"
        )
    }

    fn find(&self, key: &K) -> usize {
        let mut n = self.root;
        while n != NIL {
            n = match key.cmp(self.key(n)) {
                Ordering::Equal => return n,
                Ordering::Less => self.kid(n, 0),
                Ordering::Greater => self.kid(n, 1),
            };
        }
        NIL
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.nodes[self.find(key)].entry.as_ref().map(|e| &e.1)
    }

    /// Removes the key and returns its value.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let mut n = self.find(key);
        if n == NIL {
            return None;
        }
        if self.kid(n, 0) != NIL && self.kid(n, 1) != NIL {
            let mut next = self.kid(n, 1); // the successor: smallest key on the right
            while self.kid(next, 0) != NIL {
                next = self.kid(next, 0);
            }
            let entry = self.nodes[next].entry.take();
            let old = std::mem::replace(&mut self.nodes[n].entry, entry);
            self.nodes[next].entry = old;
            n = next; // this node has at most one child
        }
        let child = self.kid(n, usize::from(self.kid(n, 0) == NIL));
        self.replace(n, child);
        if !self.red(n) {
            self.fix_remove(child);
        }
        self.free.push(n);
        self.nodes[n].entry.take().map(|e| e.1)
    }

    /// All paths through `x` have one black node too few.
    fn fix_remove(&mut self, mut x: usize) {
        todo!(
            "while x is black and not the root: case 1 red sibling; case 2 sibling with two black kids; case 3 only the near kid is red; case 4 the far kid is red"
        )
    }

    /// The entry with the smallest key that is at least `key`.
    pub fn ceiling(&self, key: &K) -> Option<(&K, &V)> {
        todo!("walk down; remember the node each time you go left")
    }

    /// The entry with the largest key that is at most `key`.
    pub fn floor(&self, key: &K) -> Option<(&K, &V)> {
        todo!("the mirror image of ceiling; an equal key counts")
    }

    /// Checks all rules and returns the black height, or `None` if one is broken. For tests.
    pub fn black_height(&self) -> Option<usize> {
        fn check<K: Ord, V>(
            t: &RbMap<K, V>,
            n: usize,
            low: Option<&K>,
            high: Option<&K>,
        ) -> Option<usize> {
            if n == NIL {
                return Some(0);
            }
            let (key, [left, right]) = (t.key(n), t.nodes[n].kids);
            let ordered = low.is_none_or(|l| l < key) && high.is_none_or(|h| key < h);
            let red_red = t.red(n) && (t.red(left) || t.red(right));
            let linked = [left, right]
                .iter()
                .all(|&c| c == NIL || t.nodes[c].parent == n);
            let heights = (
                check(t, left, low, Some(key))?,
                check(t, right, Some(key), high)?,
            );
            (ordered && !red_red && linked && heights.0 == heights.1)
                .then(|| heights.0 + usize::from(!t.red(n)))
        }
        if self.red(self.root) || self.red(NIL) {
            return None;
        }
        check(self, self.root, None, None)
    }
}

type Link<T> = Option<Box<Treap<T>>>;

struct Treap<T> {
    value: T,
    priority: u64,
    size: usize,
    reversed: bool, // the two subtrees still have to be reversed
    left: Link<T>,
    right: Link<T>,
}

fn size<T>(t: &Link<T>) -> usize {
    t.as_ref().map_or(0, |n| n.size)
}

impl<T> Treap<T> {
    fn refresh(&mut self) {
        self.size = 1 + size(&self.left) + size(&self.right);
    }

    /// Hands a pending reversal to the children.
    fn push(&mut self) {
        todo!("if reversed: clear the flag, swap the children, flip the flag of each child")
    }
}

/// Cuts a sequence: (the first `count` items, the rest).
fn split<T>(t: Link<T>, count: usize) -> (Link<T>, Link<T>) {
    todo!(
        "push first; if the left subtree has fewer than count items, this node belongs to the first part"
    )
}

/// Joins two sequences; the higher priority becomes the root.
fn merge<T>(a: Link<T>, b: Link<T>) -> Link<T> {
    todo!("the root with the higher priority stays on top; push it before you touch its children")
}

/// A sequence that can reverse or move a whole block in O(log n) expected time.
pub struct Sequence<T> {
    root: Link<T>,
}

impl<T> Sequence<T> {
    pub fn new(items: Vec<T>) -> Self {
        let (mut root, mut seed) = (None, 0x9E37_79B9_7F4A_7C15u64);
        for value in items {
            seed ^= seed << 13; // xorshift: std has no random numbers
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let node = Treap {
                value,
                priority: seed,
                size: 1,
                reversed: false,
                left: None,
                right: None,
            };
            root = merge(root, Some(Box::new(node)));
        }
        Sequence { root }
    }

    /// Reverses the items `l..r`.
    pub fn reverse(&mut self, l: usize, r: usize) {
        todo!("cut out l..r with two splits, flip the flag of its root, merge the three parts")
    }

    /// Cuts out the items `l..r` and puts them in front of item `to` of the remaining sequence.
    pub fn move_block(&mut self, l: usize, r: usize, to: usize) {
        todo!("cut the block out, merge the rest, split the rest at `to`, merge three parts")
    }

    /// All items in order.
    pub fn into_vec(self) -> Vec<T> {
        fn walk<T>(t: Link<T>, out: &mut Vec<T>) {
            if let Some(mut n) = t {
                n.push();
                walk(n.left.take(), out);
                out.push(n.value);
                walk(n.right.take(), out);
            }
        }
        let mut out = Vec::with_capacity(size(&self.root));
        walk(self.root, &mut out);
        out
    }
}

impl Solution {
    /// LeetCode 975 — Odd Even Jump: from how many starts can you reach the last index?
    pub fn odd_even_jumps(arr: Vec<i32>) -> i32 {
        todo!("go from right to left; ceiling gives the odd jump, floor the even one")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn rb_sorted_input() {
        let mut t = RbMap::new();
        for k in 1..=1000 {
            assert_eq!(t.insert(k, k * k), None);
            assert!(t.black_height().is_some());
        }
        assert_eq!(t.len(), 1000);
        assert_eq!(t.get(&30), Some(&900));
        assert_eq!(t.insert(30, 7), Some(900)); // a new value for an old key
        for k in 1..=1000 {
            assert!(t.remove(&k).is_some());
            assert!(t.black_height().is_some());
        }
        assert!(t.is_empty());
    }

    #[test]
    fn rb_matches_btreemap() {
        let (mut t, mut expected, mut seed) = (RbMap::new(), BTreeMap::new(), 42u64);
        for i in 0..5000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = (seed >> 33) % 150;
            if (seed >> 50).is_multiple_of(2) {
                assert_eq!(t.insert(key, i), expected.insert(key, i));
            } else {
                assert_eq!(t.remove(&key), expected.remove(&key));
            }
            assert!(t.black_height().is_some());
            assert_eq!(t.len(), expected.len());
            let probe = (seed >> 20) % 160;
            assert_eq!(t.ceiling(&probe), expected.range(probe..).next());
            assert_eq!(t.floor(&probe), expected.range(..=probe).next_back());
        }
    }

    #[test]
    fn sequence_matches_vec() {
        let mut expected: Vec<u32> = (0..60).collect();
        let mut s = Sequence::new(expected.clone());
        let mut seed = 7u64;
        let mut next = |limit: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) as usize % limit
        };
        for _ in 0..500 {
            let (a, b) = (next(61), next(61));
            let (l, r) = (a.min(b), a.max(b));
            s.reverse(l, r);
            expected[l..r].reverse();
            let (l, r) = (next(30), 30 + next(31));
            let block: Vec<u32> = expected.drain(l..r).collect();
            let to = next(expected.len() + 1);
            s.move_block(l, r, to);
            expected.splice(to..to, block);
        }
        assert_eq!(s.into_vec(), expected);
    }

    #[test]
    fn odd_even_jumps_cases() {
        assert_eq!(Solution::odd_even_jumps(vec![10, 13, 12, 14, 15]), 2);
        assert_eq!(Solution::odd_even_jumps(vec![2, 3, 1, 1, 4]), 3);
        assert_eq!(Solution::odd_even_jumps(vec![5, 1, 3, 4, 2]), 3);
        assert_eq!(Solution::odd_even_jumps(vec![7]), 1);
    }
}
