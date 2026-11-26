//! DS lesson 01 — Complexity and DSA in Rust (exercises).

pub struct Solution;

impl Solution {
    /// LeetCode 1 — Two Sum: indices of the two numbers that add up to `target`.
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        todo!("HashMap from value to index; look up target - n before inserting n")
    }

    /// LeetCode 7 — Reverse Integer: 0 when the reversed value does not fit in an `i32`.
    pub fn reverse(x: i32) -> i32 {
        todo!("peel digits with % 10; use checked_mul and checked_add; return 0 on None")
    }
}

/// LeetCode 217 — Contains Duplicate.
pub fn contains_duplicate(nums: Vec<i32>) -> bool {
    todo!("HashSet::insert returns false when the value was already there")
}

/// Sum of all values as an `i32`, or `None` if any partial sum overflows.
pub fn checked_sum(nums: &[i32]) -> Option<i32> {
    todo!("try_fold with checked_add")
}

/// In-bounds orthogonal neighbours of `(r, c)` in a `rows` x `cols` grid, in the order
/// up, down, left, right. No `usize` ever goes below zero.
pub fn grid_neighbours(r: usize, c: usize, rows: usize, cols: usize) -> Vec<(usize, usize)> {
    todo!("test r > 0 before r - 1; test r + 1 < rows")
}

/// The midpoint of `lo..hi` that cannot overflow, for any `usize` pair with `lo <= hi`.
pub fn safe_mid(lo: usize, hi: usize) -> usize {
    todo!("lo + (hi - lo) / 2")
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
