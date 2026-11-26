//! DS lesson 01 — Complexity and DSA in Rust (reference solutions).

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// LeetCode 1 — Two Sum: indices of the two numbers that add up to `target`.
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen: HashMap<i32, usize> = HashMap::new();
        for (i, &n) in nums.iter().enumerate() {
            if let Some(&j) = seen.get(&(target - n)) {
                return vec![j as i32, i as i32];
            }
            seen.insert(n, i);
        }
        vec![]
    }

    /// LeetCode 7 — Reverse Integer: 0 when the reversed value does not fit in an `i32`.
    pub fn reverse(x: i32) -> i32 {
        let mut x = x;
        let mut out: i32 = 0;
        while x != 0 {
            let digit = x % 10;
            x /= 10;
            out = match out.checked_mul(10).and_then(|v| v.checked_add(digit)) {
                Some(v) => v,
                None => return 0,
            };
        }
        out
    }
}

/// LeetCode 217 — Contains Duplicate.
pub fn contains_duplicate(nums: Vec<i32>) -> bool {
    let mut seen = HashSet::new();
    nums.into_iter().any(|n| !seen.insert(n))
}

/// Sum of all values as an `i32`, or `None` if any partial sum overflows.
pub fn checked_sum(nums: &[i32]) -> Option<i32> {
    nums.iter().try_fold(0i32, |acc, &n| acc.checked_add(n))
}

/// In-bounds orthogonal neighbours of `(r, c)` in a `rows` x `cols` grid, in the order
/// up, down, left, right. No `usize` ever goes below zero.
pub fn grid_neighbours(r: usize, c: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if r > 0 {
        out.push((r - 1, c));
    }
    if r + 1 < rows {
        out.push((r + 1, c));
    }
    if c > 0 {
        out.push((r, c - 1));
    }
    if c + 1 < cols {
        out.push((r, c + 1));
    }
    out
}

/// The midpoint of `lo..hi` that cannot overflow, for any `usize` pair with `lo <= hi`.
pub fn safe_mid(lo: usize, hi: usize) -> usize {
    lo + (hi - lo) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_cases() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
        assert_eq!(Solution::two_sum(vec![3, 2, 4], 6), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![0, 1]);
        assert_eq!(Solution::two_sum(vec![1, 2], 10), Vec::<i32>::new());
    }

    #[test]
    fn reverse_cases() {
        assert_eq!(Solution::reverse(123), 321);
        assert_eq!(Solution::reverse(-123), -321);
        assert_eq!(Solution::reverse(120), 21);
        assert_eq!(Solution::reverse(0), 0);
        assert_eq!(Solution::reverse(1_534_236_469), 0); // reversed value > i32::MAX
        assert_eq!(Solution::reverse(i32::MIN), 0);
    }

    #[test]
    fn duplicate_cases() {
        assert!(contains_duplicate(vec![1, 2, 3, 1]));
        assert!(!contains_duplicate(vec![1, 2, 3, 4]));
        assert!(!contains_duplicate(vec![]));
    }

    #[test]
    fn checked_sum_cases() {
        assert_eq!(checked_sum(&[1, 2, 3]), Some(6));
        assert_eq!(checked_sum(&[]), Some(0));
        assert_eq!(checked_sum(&[i32::MAX, 1]), None);
        assert_eq!(checked_sum(&[i32::MAX, 1, -5]), None); // the overflow happens midway
        assert_eq!(checked_sum(&[i32::MAX, -1, 1]), Some(i32::MAX));
    }

    #[test]
    fn neighbour_cases() {
        assert_eq!(grid_neighbours(0, 0, 3, 3), vec![(1, 0), (0, 1)]);
        assert_eq!(
            grid_neighbours(1, 1, 3, 3),
            vec![(0, 1), (2, 1), (1, 0), (1, 2)]
        );
        assert_eq!(grid_neighbours(2, 3, 3, 4), vec![(1, 3), (2, 2)]);
        assert_eq!(grid_neighbours(0, 0, 1, 1), Vec::<(usize, usize)>::new());
    }

    #[test]
    fn safe_mid_cases() {
        assert_eq!(safe_mid(0, 10), 5);
        assert_eq!(safe_mid(3, 4), 3);
        assert_eq!(safe_mid(usize::MAX - 2, usize::MAX), usize::MAX - 1);
        assert_eq!(safe_mid(7, 7), 7);
    }
}
