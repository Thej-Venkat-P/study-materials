//! DSA lesson 29 — Segment tree variants (reference solutions).
//!
//! The lesson is `08-dsa/29_segment_tree_variants.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_29` (from `09-rust/code`).

#![allow(clippy::ptr_arg)]
// LeetCode hands us owned `Vec`s; we keep its exact signatures
// `k & k.wrapping_neg()` compiles on every judge's Rust version; Rust 1.97+ also has `isolate_lowest_one()`.
#![allow(clippy::manual_isolate_lowest_one)]

pub struct Solution;

/// Persistent counting tree: version `v` knows the first `v` numbers.
/// Node 0 is the empty subtree; its children are node 0 again.
pub struct RangeKth {
    values: Vec<i32>, // sorted, distinct: the rank of a value is its index here
    left: Vec<usize>,
    right: Vec<usize>,
    count: Vec<usize>,
    roots: Vec<usize>,
}

impl RangeKth {
    pub fn new(nums: &[i32]) -> Self {
        let mut values = nums.to_vec();
        values.sort_unstable();
        values.dedup();
        let mut tree = RangeKth {
            values,
            left: vec![0],
            right: vec![0],
            count: vec![0],
            roots: vec![0],
        };
        for x in nums {
            let rank = tree.values.partition_point(|v| v < x);
            let newest = tree.roots[tree.roots.len() - 1];
            let root = tree.copy_with(newest, 0, tree.values.len() - 1, rank);
            tree.roots.push(root);
        }
        tree
    }

    /// A copy of `node` (which covers the ranks `lo..=hi`) with one more number of this rank.
    fn copy_with(&mut self, node: usize, lo: usize, hi: usize, rank: usize) -> usize {
        let new = self.count.len();
        self.left.push(self.left[node]);
        self.right.push(self.right[node]);
        self.count.push(self.count[node] + 1);
        if lo < hi {
            let mid = lo + (hi - lo) / 2;
            if rank <= mid {
                let child = self.copy_with(self.left[node], lo, mid, rank);
                self.left[new] = child;
            } else {
                let child = self.copy_with(self.right[node], mid + 1, hi, rank);
                self.right[new] = child;
            }
        }
        new
    }

    /// The k-th smallest number (k from 0) of `nums[l..=r]`.
    pub fn kth(&self, l: usize, r: usize, mut k: usize) -> i32 {
        let (mut old, mut new) = (self.roots[l], self.roots[r + 1]);
        let (mut lo, mut hi) = (0, self.values.len() - 1);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let smaller = self.count[self.left[new]] - self.count[self.left[old]];
            if k < smaller {
                (old, new, hi) = (self.left[old], self.left[new], mid);
            } else {
                k -= smaller;
                (old, new, lo) = (self.right[old], self.right[new], mid + 1);
            }
        }
        self.values[lo]
    }

    /// Number of stored nodes, without the shared empty node.
    pub fn nodes(&self) -> usize {
        self.count.len() - 1
    }
}

#[derive(Default, Clone, Copy)]
struct Grown {
    left: usize,
    right: usize,
    plus: i32, // bookings that cover this whole segment; stays here, is never pushed down
    most: i32, // the largest overlap inside this segment, without notes from above
}

/// LeetCode 732 — My Calendar III: a tree over 0..2^30 that grows on demand.
pub struct MyCalendarThree {
    nodes: Vec<Grown>, // node 0 = missing, node 1 = root
}

impl Default for MyCalendarThree {
    fn default() -> Self {
        Self::new()
    }
}

impl MyCalendarThree {
    pub fn new() -> Self {
        MyCalendarThree {
            nodes: vec![Grown::default(); 2],
        }
    }

    fn add(&mut self, node: usize, lo: i32, hi: i32, l: i32, r: i32) {
        if l <= lo && hi <= r {
            self.nodes[node].plus += 1;
            self.nodes[node].most += 1;
            return;
        }
        let mid = lo + (hi - lo) / 2;
        if l <= mid {
            if self.nodes[node].left == 0 {
                self.nodes[node].left = self.nodes.len();
                self.nodes.push(Grown::default());
            }
            self.add(self.nodes[node].left, lo, mid, l, r);
        }
        if r > mid {
            if self.nodes[node].right == 0 {
                self.nodes[node].right = self.nodes.len();
                self.nodes.push(Grown::default());
            }
            self.add(self.nodes[node].right, mid + 1, hi, l, r);
        }
        let Grown { left, right, .. } = self.nodes[node];
        let below = self.nodes[left].most.max(self.nodes[right].most);
        self.nodes[node].most = self.nodes[node].plus + below;
    }

    /// Books the half-open range `start..end`; returns the largest overlap so far.
    pub fn book(&mut self, start: i32, end: i32) -> i32 {
        self.add(1, 0, (1 << 30) - 1, start, end - 1);
        self.nodes[1].most
    }
}

/// Static interval tree over closed intervals: a balanced tree that lies in a sorted `Vec`.
pub struct IntervalTree {
    items: Vec<(i32, i32)>, // sorted by start; the middle of a range is the top of its subtree
    reach: Vec<i32>,        // the largest end in the subtree of this item
}

impl IntervalTree {
    pub fn new(mut items: Vec<(i32, i32)>) -> Self {
        fn build(items: &[(i32, i32)], reach: &mut [i32]) -> i32 {
            if items.is_empty() {
                return i32::MIN;
            }
            let mid = items.len() / 2;
            let left = build(&items[..mid], &mut reach[..mid]);
            let right = build(&items[mid + 1..], &mut reach[mid + 1..]);
            reach[mid] = items[mid].1.max(left).max(right);
            reach[mid]
        }
        items.sort_unstable();
        let mut reach = vec![0; items.len()];
        build(&items, &mut reach);
        IntervalTree { items, reach }
    }

    /// All intervals that share at least one point with `a..=b`, sorted by start.
    pub fn overlapping(&self, a: i32, b: i32) -> Vec<(i32, i32)> {
        let mut found = Vec::new();
        self.walk(0, self.items.len(), a, b, &mut found);
        found
    }

    fn walk(&self, lo: usize, hi: usize, a: i32, b: i32, found: &mut Vec<(i32, i32)>) {
        if lo == hi {
            return;
        }
        let mid = lo + (hi - lo) / 2;
        if self.reach[mid] < a {
            return; // everything in this subtree ends before a
        }
        self.walk(lo, mid, a, b, found);
        let (start, end) = self.items[mid];
        if start <= b {
            if a <= end {
                found.push((start, end));
            }
            self.walk(mid + 1, hi, a, b, found);
        }
    }
}

/// LeetCode 308 — Range Sum Query 2D - Mutable: a Fenwick tree of Fenwick trees.
pub struct NumMatrix {
    matrix: Vec<Vec<i32>>,
    cells: Vec<Vec<i32>>, // one row and one column more than the matrix
}

impl NumMatrix {
    pub fn new(matrix: Vec<Vec<i32>>) -> Self {
        let (rows, cols) = (matrix.len(), matrix[0].len());
        let mut tree = NumMatrix {
            matrix: vec![vec![0; cols]; rows],
            cells: vec![vec![0; cols + 1]; rows + 1],
        };
        for (r, row) in matrix.iter().enumerate() {
            for (c, &value) in row.iter().enumerate() {
                tree.update(r as i32, c as i32, value);
            }
        }
        tree
    }

    pub fn update(&mut self, row: i32, col: i32, val: i32) {
        let (r, c) = (row as usize, col as usize);
        let delta = val - self.matrix[r][c];
        self.matrix[r][c] = val;
        let mut i = r + 1;
        while i < self.cells.len() {
            let mut j = c + 1;
            while j < self.cells[i].len() {
                self.cells[i][j] += delta;
                j += j & j.wrapping_neg(); // the lowest 1 of j
            }
            i += i & i.wrapping_neg();
        }
    }

    /// Sum of the first `rows` rows and the first `cols` columns.
    fn prefix(&self, rows: usize, cols: usize) -> i32 {
        let (mut total, mut i) = (0, rows);
        while i > 0 {
            let mut j = cols;
            while j > 0 {
                total += self.cells[i][j];
                j &= j - 1;
            }
            i &= i - 1;
        }
        total
    }

    pub fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        let (top, left) = (row1 as usize, col1 as usize);
        let (bottom, right) = (row2 as usize + 1, col2 as usize + 1);
        self.prefix(bottom, right) - self.prefix(top, right) - self.prefix(bottom, left)
            + self.prefix(top, left)
    }
}

/// How much of the sorted coordinates `ys` is covered; changed by the sweep line.
struct Coverage {
    ys: Vec<i32>,
    times: Vec<i32>, // how often this whole segment is covered by one rectangle
    covered: Vec<i64>,
}

impl Coverage {
    /// Adds `delta` to the pieces `first..=last`; piece i reaches from `ys[i]` to `ys[i + 1]`.
    fn change(&mut self, at: (usize, usize, usize), first: usize, last: usize, delta: i32) {
        let (node, lo, hi) = at;
        if last < lo || hi < first {
            return;
        }
        if first <= lo && hi <= last {
            self.times[node] += delta;
        } else {
            let mid = lo + (hi - lo) / 2;
            self.change((2 * node, lo, mid), first, last, delta);
            self.change((2 * node + 1, mid + 1, hi), first, last, delta);
        }
        self.covered[node] = if self.times[node] > 0 {
            (self.ys[hi + 1] - self.ys[lo]) as i64
        } else if lo == hi {
            0
        } else {
            self.covered[2 * node] + self.covered[2 * node + 1]
        };
    }
}

impl Solution {
    /// LeetCode 850 — Rectangle Area II: sweep over x, compressed y coordinates in a segment tree.
    pub fn rectangle_area(rectangles: Vec<Vec<i32>>) -> i32 {
        let mut ys: Vec<i32> = rectangles.iter().flat_map(|r| [r[1], r[3]]).collect();
        ys.sort_unstable();
        ys.dedup();
        let pieces = ys.len() - 1;
        let mut events: Vec<(i32, i32, usize, usize)> = Vec::new();
        for r in &rectangles {
            let first = ys.partition_point(|&y| y < r[1]);
            let end = ys.partition_point(|&y| y < r[3]);
            events.push((r[0], 1, first, end - 1));
            events.push((r[2], -1, first, end - 1));
        }
        events.sort_unstable();
        let mut line = Coverage {
            ys,
            times: vec![0; 4 * pieces],
            covered: vec![0; 4 * pieces],
        };
        let (mut area, mut before) = (0i64, 0);
        for (x, delta, first, last) in events {
            // both factors can reach 10^9: reduce after every step
            area = (area + (x - before) as i64 * line.covered[1]) % 1_000_000_007;
            line.change((1, 0, pieces - 1), first, last, delta);
            before = x;
        }
        area as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Small deterministic random numbers (a linear congruential generator).
    struct Random(u64);

    impl Random {
        fn below(&mut self, n: u64) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((self.0 >> 33) % n) as usize
        }
    }

    #[test]
    fn range_kth_matches_sorting() {
        let mut rng = Random(42);
        let nums: Vec<i32> = (0..200).map(|_| rng.below(50) as i32 - 25).collect();
        let tree = RangeKth::new(&nums);
        for _ in 0..2000 {
            let (a, b) = (rng.below(200), rng.below(200));
            let (l, r) = (a.min(b), a.max(b));
            let mut part = nums[l..=r].to_vec();
            part.sort_unstable();
            let k = rng.below(part.len() as u64);
            assert_eq!(tree.kth(l, r, k), part[k]);
        }
    }

    #[test]
    fn range_kth_small() {
        let tree = RangeKth::new(&[5, 3, 7, 9, 6, 4, 1, 2]);
        assert_eq!(tree.kth(2, 6, 0), 1);
        assert_eq!(tree.kth(2, 6, 2), 6);
        assert_eq!(tree.nodes(), 8 * 4); // eight leaves: a path has four nodes
        assert_eq!(RangeKth::new(&[7]).kth(0, 0, 0), 7);
    }

    #[test]
    fn my_calendar_three_cases() {
        let mut calendar = MyCalendarThree::new();
        let books = [(10, 20), (50, 60), (10, 40), (5, 15), (5, 10), (25, 55)];
        let answers: Vec<i32> = books.iter().map(|&(s, e)| calendar.book(s, e)).collect();
        assert_eq!(answers, [1, 1, 2, 3, 3, 3]);
        assert_eq!(MyCalendarThree::new().book(0, 1_000_000_000), 1);
    }

    #[test]
    fn my_calendar_three_matches_counting() {
        let (mut rng, mut calendar, mut used) = (Random(7), MyCalendarThree::new(), vec![0; 100]);
        for _ in 0..200 {
            let start = rng.below(90);
            let end = start + 1 + rng.below(10);
            used[start..end].iter_mut().for_each(|x| *x += 1);
            let most = *used.iter().max().unwrap();
            assert_eq!(calendar.book(start as i32, end as i32), most);
        }
    }

    #[test]
    fn interval_tree_matches_scan() {
        let mut rng = Random(3);
        for n in [0, 1, 2, 7, 100] {
            let mut items: Vec<(i32, i32)> = (0..n)
                .map(|_| (rng.below(100) as i32, rng.below(20) as i32))
                .map(|(start, length)| (start, start + length))
                .collect();
            let tree = IntervalTree::new(items.clone());
            items.sort_unstable();
            for a in -2..122 {
                for b in [a, a + 5] {
                    let hits = items.iter().filter(|(s, e)| *s <= b && a <= *e);
                    assert_eq!(tree.overlapping(a, b), hits.copied().collect::<Vec<_>>());
                }
            }
        }
    }

    #[test]
    fn num_matrix_matches_adding() {
        let (mut rng, mut plain) = (Random(5), vec![vec![1; 5]; 7]);
        let mut tree = NumMatrix::new(plain.clone());
        for _ in 0..500 {
            let (r, c, val) = (rng.below(7), rng.below(5), rng.below(100) as i32 - 50);
            plain[r][c] = val;
            tree.update(r as i32, c as i32, val);
            let (r2, c2) = (r + rng.below(7 - r as u64), c + rng.below(5 - c as u64));
            let sum: i32 = plain[r..=r2].iter().flat_map(|row| &row[c..=c2]).sum();
            assert_eq!(
                tree.sum_region(r as i32, c as i32, r2 as i32, c2 as i32),
                sum
            );
        }
    }

    #[test]
    fn rectangle_area_cases() {
        let three = vec![vec![0, 0, 2, 2], vec![1, 0, 2, 3], vec![1, 0, 3, 1]];
        assert_eq!(Solution::rectangle_area(three), 6);
        let big = vec![vec![0, 0, 1_000_000_000, 1_000_000_000]];
        assert_eq!(Solution::rectangle_area(big), 49);
        let twice = vec![vec![0, 0, 3, 3], vec![0, 0, 3, 3], vec![1, 1, 2, 2]];
        assert_eq!(Solution::rectangle_area(twice), 9);
    }
}
