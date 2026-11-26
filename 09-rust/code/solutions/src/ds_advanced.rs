//! DS lesson 12 — Advanced structures for DSA (reference solutions).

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
        let rows = matrix.len();
        let cols = matrix.first().map_or(0, |row| row.len());
        let mut prefix = vec![vec![0; cols + 1]; rows + 1];
        for r in 0..rows {
            for c in 0..cols {
                prefix[r + 1][c + 1] =
                    matrix[r][c] + prefix[r][c + 1] + prefix[r + 1][c] - prefix[r][c];
            }
        }
        NumMatrix { prefix }
    }

    pub fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        let (r1, c1, r2, c2) = (row1 as usize, col1 as usize, row2 as usize, col2 as usize);
        let p = &self.prefix;
        p[r2 + 1][c2 + 1] - p[r1][c2 + 1] - p[r2 + 1][c1] + p[r1][c1] // inclusion-exclusion
    }
}

/// A Fenwick tree (binary indexed tree): point update and prefix sum, both O(log n).
pub struct Fenwick {
    tree: Vec<i64>, // 1-based; tree[k] covers the last `lowbit(k)` elements ending at k
}

impl Fenwick {
    pub fn new(n: usize) -> Self {
        Fenwick {
            tree: vec![0; n + 1],
        }
    }

    /// Add `delta` to element `i` (0-based).
    pub fn add(&mut self, i: usize, delta: i64) {
        let mut k = i + 1;
        while k < self.tree.len() {
            self.tree[k] += delta;
            k += k & k.wrapping_neg(); // jump to the next node that covers k
        }
    }

    /// Sum of the first `end` elements, i.e. elements `0..end`.
    pub fn prefix_sum(&self, end: usize) -> i64 {
        let (mut k, mut sum) = (end, 0);
        while k > 0 {
            sum += self.tree[k];
            k &= k - 1; // clear the lowest set bit: jump to the node just before this block
        }
        sum
    }

    /// Sum of elements `l..r` (half-open).
    pub fn range_sum(&self, l: usize, r: usize) -> i64 {
        self.prefix_sum(r) - self.prefix_sum(l)
    }
}

/// A bottom-up segment tree for range sums: point assignment and range query, both O(log n).
pub struct SegmentTree {
    n: usize,
    tree: Vec<i64>, // leaves at n..2n, node i has children 2i and 2i + 1
}

impl SegmentTree {
    pub fn new(values: &[i64]) -> Self {
        let n = values.len();
        let mut tree = vec![0; 2 * n];
        tree[n..].copy_from_slice(values);
        for i in (1..n).rev() {
            tree[i] = tree[2 * i] + tree[2 * i + 1];
        }
        SegmentTree { n, tree }
    }

    /// Set element `i` to `value`.
    pub fn update(&mut self, i: usize, value: i64) {
        let mut p = i + self.n;
        self.tree[p] = value;
        while p > 1 {
            p /= 2;
            self.tree[p] = self.tree[2 * p] + self.tree[2 * p + 1];
        }
    }

    /// Sum of elements `l..r` (half-open).
    pub fn query(&self, l: usize, r: usize) -> i64 {
        let (mut l, mut r) = (l + self.n, r + self.n);
        let mut sum = 0;
        while l < r {
            if l & 1 == 1 {
                sum += self.tree[l]; // l is a right child: take it and step right
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                sum += self.tree[r]; // r - 1 is a left child: take it
            }
            l /= 2;
            r /= 2;
        }
        sum
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 78 — Subsets: every bitmask from 0 to 2^n - 1 is one subset.
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let n = nums.len();
        (0..1u32 << n)
            .map(|mask| {
                (0..n)
                    .filter(|&i| mask >> i & 1 == 1) // is bit i of the mask set?
                    .map(|i| nums[i])
                    .collect()
            })
            .collect()
    }

    /// LeetCode 1109 — Corporate Flight Bookings: a difference array, then one prefix-sum pass.
    pub fn corp_flight_bookings(bookings: Vec<Vec<i32>>, n: i32) -> Vec<i32> {
        let n = n as usize;
        let mut diff = vec![0i32; n + 1];
        for b in &bookings {
            let (first, last, seats) = (b[0] as usize, b[1] as usize, b[2]);
            diff[first - 1] += seats; // +seats starts at flight `first` ...
            diff[last] -= seats; // ... and is cancelled after flight `last`
        }
        let mut running = 0;
        diff[..n]
            .iter()
            .map(|d| {
                running += d;
                running
            })
            .collect()
    }

    /// LeetCode 322 — Coin Change: `dp[a]` is the fewest coins that make amount `a`.
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let unreachable = amount + 1; // more coins than any real answer can use
        let mut dp = vec![unreachable; amount + 1];
        dp[0] = 0;
        for a in 1..=amount {
            for &coin in &coins {
                let coin = coin as usize;
                if coin <= a {
                    dp[a] = dp[a].min(dp[a - coin] + 1);
                }
            }
        }
        if dp[amount] == unreachable {
            -1
        } else {
            dp[amount] as i32
        }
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
