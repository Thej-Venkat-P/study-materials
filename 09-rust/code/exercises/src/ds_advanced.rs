//! DS lesson 12 — Advanced structures for DSA (exercises).

// `k & k.wrapping_neg()` is the classic lowest-set-bit idiom and compiles on every judge's Rust version;
// newer toolchains also offer `isolate_lowest_one()`, which clippy would prefer.
#![allow(clippy::manual_isolate_lowest_one)]

/// LeetCode 304 — Range Sum Query 2D (immutable): a 2-D prefix-sum table.
pub struct NumMatrix {
    // prefix[r][c] = sum of matrix[0..r][0..c] (one extra row and column of zeros: no edge cases)
    prefix: Vec<Vec<i32>>,
}

impl NumMatrix {
    pub fn new(matrix: Vec<Vec<i32>>) -> Self {
        todo!("allocate and build the prefix table / tree")
    }

    pub fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        todo!("inclusion-exclusion on four prefix cells")
    }
}

/// A Fenwick tree (binary indexed tree): point update and prefix sum, both O(log n).
pub struct Fenwick {
    tree: Vec<i64>, // 1-based; tree[k] covers the last `lowbit(k)` elements ending at k
}

impl Fenwick {
    pub fn new(n: usize) -> Self {
        todo!("allocate and build the prefix table / tree")
    }

    /// Add `delta` to element `i` (0-based).
    pub fn add(&mut self, i: usize, delta: i64) {
        todo!("walk k += k & k.wrapping_neg()")
    }

    /// Sum of the first `end` elements, i.e. elements `0..end`.
    pub fn prefix_sum(&self, end: usize) -> i64 {
        todo!("walk k &= k - 1, adding tree[k]")
    }

    /// Sum of elements `l..r` (half-open).
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        todo!("two prefix sums")
    }
}

/// A bottom-up segment tree for range sums: point assignment and range query, both O(log n).
pub struct SegmentTree {
    n: usize,
    tree: Vec<i64>, // leaves at n..2n, node i has children 2i and 2i + 1
}

impl SegmentTree {
    pub fn new(values: &[i64]) -> Self {
        todo!("allocate and build the prefix table / tree")
    }

    /// Set element `i` to `value`.
    pub fn update(&mut self, i: usize, value: i64) {
        todo!("set the leaf, then recompute the parents")
    }

    /// Sum of elements `l..r` (half-open).
    pub fn query(&self, l: usize, r: usize) -> i64 {
        todo!("half-open bottom-up loop")
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 78 — Subsets: every bitmask from 0 to 2^n - 1 is one subset.
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!("one bitmask per subset")
    }

    /// LeetCode 1109 — Corporate Flight Bookings: a difference array, then one prefix-sum pass.
    pub fn corp_flight_bookings(bookings: Vec<Vec<i32>>, n: i32) -> Vec<i32> {
        todo!("difference array + running sum")
    }

    /// LeetCode 322 — Coin Change: `dp[a]` is the fewest coins that make amount `a`.
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        todo!("dp over amounts; unreachable = amount + 1")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subsets_cases() {
        let mut got = Solution::subsets(vec![1, 2, 3]);
        got.sort();
        let want = vec![
            vec![],
            vec![1],
            vec![1, 2],
            vec![1, 2, 3],
            vec![1, 3],
            vec![2],
            vec![2, 3],
            vec![3],
        ];
        assert_eq!(got, want);
        assert_eq!(Solution::subsets(vec![]), vec![Vec::<i32>::new()]);
        assert_eq!(Solution::subsets(vec![0]).len(), 2);
        assert_eq!(Solution::subsets((1..=10).collect()).len(), 1024);
    }

    #[test]
    fn num_matrix_cases() {
        let m = NumMatrix::new(vec![
            vec![3, 0, 1, 4, 2],
            vec![5, 6, 3, 2, 1],
            vec![1, 2, 0, 1, 5],
            vec![4, 1, 0, 1, 7],
            vec![1, 0, 3, 0, 5],
        ]);
        assert_eq!(m.sum_region(2, 1, 4, 3), 8);
        assert_eq!(m.sum_region(1, 1, 2, 2), 11);
        assert_eq!(m.sum_region(1, 2, 2, 4), 12);
        assert_eq!(m.sum_region(0, 0, 4, 4), 58);
        assert_eq!(m.sum_region(3, 3, 3, 3), 1);
    }

    #[test]
    fn corp_flight_bookings_cases() {
        let b = vec![vec![1, 2, 10], vec![2, 3, 20], vec![2, 5, 25]];
        assert_eq!(
            Solution::corp_flight_bookings(b, 5),
            vec![10, 55, 45, 25, 25]
        );
        assert_eq!(
            Solution::corp_flight_bookings(vec![vec![1, 2, 10], vec![2, 2, 15]], 2),
            vec![10, 25]
        );
        assert_eq!(Solution::corp_flight_bookings(vec![], 3), vec![0, 0, 0]);
    }

    #[test]
    fn fenwick_cases() {
        let mut f = Fenwick::new(8);
        for (i, v) in [5, 3, 7, 9, 6, 4, 1, 2].iter().enumerate() {
            f.add(i, *v);
        }
        assert_eq!(f.prefix_sum(0), 0);
        assert_eq!(f.prefix_sum(1), 5);
        assert_eq!(f.prefix_sum(4), 24);
        assert_eq!(f.prefix_sum(8), 37);
        assert_eq!(f.range_sum(2, 6), 26);
        f.add(3, -9); // element 3: 9 -> 0
        assert_eq!(f.prefix_sum(4), 15);
        assert_eq!(f.range_sum(3, 4), 0);
        // brute-force cross-check
        let mut g = Fenwick::new(50);
        let mut plain = vec![0i64; 50];
        for (i, slot) in plain.iter_mut().enumerate() {
            let v = (i as i64 * 37) % 11 - 5;
            g.add(i, v);
            *slot += v;
        }
        for end in 0..=50 {
            assert_eq!(g.prefix_sum(end), plain[..end].iter().sum::<i64>());
        }
    }

    #[test]
    fn segment_tree_cases() {
        let mut t = SegmentTree::new(&[1, 3, 5, 7, 9, 11]); // n = 6, not a power of two
        assert_eq!(t.query(0, 6), 36);
        assert_eq!(t.query(1, 4), 15);
        assert_eq!(t.query(2, 3), 5);
        assert_eq!(t.query(3, 3), 0);
        t.update(1, 10);
        assert_eq!(t.query(0, 3), 16);
        assert_eq!(t.query(0, 6), 43);
        let empty = SegmentTree::new(&[]);
        assert_eq!(empty.query(0, 0), 0);
        let one = SegmentTree::new(&[4]);
        assert_eq!(one.query(0, 1), 4);
    }

    #[test]
    fn coin_change_cases() {
        assert_eq!(Solution::coin_change(vec![1, 2, 5], 11), 3);
        assert_eq!(Solution::coin_change(vec![2], 3), -1);
        assert_eq!(Solution::coin_change(vec![1], 0), 0);
        assert_eq!(Solution::coin_change(vec![186, 419, 83, 408], 6249), 20);
    }
}
