//! DSA lesson 27 — Red–black trees and treaps (reference solutions).
//!
//! The lesson is `08-dsa/27_red_black_trees_and_treaps.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_27` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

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
        let parent = self.nodes[old].parent;
        if parent == NIL {
            self.root = new;
        } else {
            let side = self.side_of(old);
            self.nodes[parent].kids[side] = new;
        }
        self.nodes[new].parent = parent; // also for NIL: remove() needs it
    }

    /// `n` goes down to `side`; its child on the other side moves up.
    fn rotate(&mut self, n: usize, side: usize) {
        let up = self.kid(n, 1 - side);
        let inner = self.kid(up, side);
        self.nodes[n].kids[1 - side] = inner;
        if inner != NIL {
            self.nodes[inner].parent = n;
        }
        self.replace(n, up);
        self.nodes[up].kids[side] = n;
        self.nodes[n].parent = up;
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
        while self.red(self.nodes[n].parent) {
            let mut parent = self.nodes[n].parent;
            let grand = self.nodes[parent].parent;
            let side = self.side_of(parent);
            let uncle = self.kid(grand, 1 - side);
            if self.red(uncle) {
                // case 1: push the black of the grandparent down
                self.nodes[parent].red = false;
                self.nodes[uncle].red = false;
                self.nodes[grand].red = true;
                n = grand;
                continue;
            }
            if self.side_of(n) != side {
                self.rotate(parent, side); // case 2: the inner child becomes an outer one
                parent = n;
            }
            self.nodes[parent].red = false; // case 3
            self.nodes[grand].red = true;
            self.rotate(grand, 1 - side);
            break;
        }
        let root = self.root;
        self.nodes[root].red = false;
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
        while x != self.root && !self.red(x) {
            let parent = self.nodes[x].parent;
            let side = self.side_of(x);
            let mut sibling = self.kid(parent, 1 - side);
            if self.red(sibling) {
                self.nodes[sibling].red = false; // case 1: get a black sibling
                self.nodes[parent].red = true;
                self.rotate(parent, side);
                sibling = self.kid(parent, 1 - side);
            }
            let near = self.kid(sibling, side);
            let mut far = self.kid(sibling, 1 - side);
            if !self.red(near) && !self.red(far) {
                self.nodes[sibling].red = true; // case 2: both sides lack one now
                x = parent;
                continue;
            }
            if !self.red(far) {
                self.nodes[near].red = false; // case 3: the red one moves to the far side
                self.nodes[sibling].red = true;
                self.rotate(sibling, 1 - side);
                (sibling, far) = (near, sibling);
            }
            self.nodes[sibling].red = self.red(parent); // case 4: borrow from the sibling
            self.nodes[parent].red = false;
            self.nodes[far].red = false;
            self.rotate(parent, side);
            return;
        }
        self.nodes[x].red = false;
    }

    /// The entry with the smallest key that is at least `key`.
    pub fn ceiling(&self, key: &K) -> Option<(&K, &V)> {
        let (mut n, mut best) = (self.root, NIL);
        while n != NIL {
            let side = usize::from(self.key(n) < key);
            if side == 0 {
                best = n;
            }
            n = self.kid(n, side);
        }
        self.nodes[best].entry.as_ref().map(|(k, v)| (k, v))
    }

    /// The entry with the largest key that is at most `key`.
    pub fn floor(&self, key: &K) -> Option<(&K, &V)> {
        let (mut n, mut best) = (self.root, NIL);
        while n != NIL {
            let side = usize::from(self.key(n) <= key);
            if side == 1 {
                best = n;
            }
            n = self.kid(n, side);
        }
        self.nodes[best].entry.as_ref().map(|(k, v)| (k, v))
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
        if self.reversed {
            self.reversed = false;
            std::mem::swap(&mut self.left, &mut self.right);
            for kid in [&mut self.left, &mut self.right].into_iter().flatten() {
                kid.reversed = !kid.reversed;
            }
        }
    }
}

/// Cuts a sequence: (the first `count` items, the rest).
fn split<T>(t: Link<T>, count: usize) -> (Link<T>, Link<T>) {
    let Some(mut n) = t else { return (None, None) };
    n.push();
    if size(&n.left) < count {
        let (a, b) = split(n.right.take(), count - size(&n.left) - 1);
        n.right = a;
        n.refresh();
        (Some(n), b)
    } else {
        let (a, b) = split(n.left.take(), count);
        n.left = b;
        n.refresh();
        (a, Some(n))
    }
}

/// Joins two sequences; the higher priority becomes the root.
fn merge<T>(a: Link<T>, b: Link<T>) -> Link<T> {
    match (a, b) {
        (None, t) | (t, None) => t,
        (Some(mut x), Some(mut y)) => {
            if x.priority > y.priority {
                x.push();
                x.right = merge(x.right.take(), Some(y));
                x.refresh();
                Some(x)
            } else {
                y.push();
                y.left = merge(Some(x), y.left.take());
                y.refresh();
                Some(y)
            }
        }
    }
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
        let (rest, c) = split(self.root.take(), r);
        let (a, mut b) = split(rest, l);
        if let Some(n) = &mut b {
            n.reversed = !n.reversed;
        }
        self.root = merge(merge(a, b), c);
    }

    /// Cuts out the items `l..r` and puts them in front of item `to` of the remaining sequence.
    pub fn move_block(&mut self, l: usize, r: usize, to: usize) {
        let (rest, c) = split(self.root.take(), r);
        let (a, block) = split(rest, l);
        let (front, back) = split(merge(a, c), to);
        self.root = merge(merge(front, block), back);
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
        let n = arr.len();
        let (mut odd, mut even) = (vec![false; n], vec![false; n]); // the next jump is odd / even
        (odd[n - 1], even[n - 1]) = (true, true);
        let mut later = RbMap::new(); // value -> its smallest index to the right of i
        later.insert(arr[n - 1], n - 1);
        for i in (0..n - 1).rev() {
            odd[i] = later.ceiling(&arr[i]).is_some_and(|(_, &j)| even[j]);
            even[i] = later.floor(&arr[i]).is_some_and(|(_, &j)| odd[j]);
            later.insert(arr[i], i);
        }
        odd.iter().filter(|&&good| good).count() as i32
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
