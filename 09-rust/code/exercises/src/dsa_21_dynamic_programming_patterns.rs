//! DSA lesson 21 — Dynamic programming patterns (exercises).
//!
//! The lesson is `08-dsa/21_dynamic_programming_patterns.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_21` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures
#![allow(unused_imports)] // the imports are for your solutions

pub struct Solution;

impl Solution {
    /// LeetCode 416 — Partition Equal Subset Sum: 0/1 knapsack, so the weights run backwards.
    pub fn can_partition(nums: Vec<i32>) -> bool {
        todo!(
            "return false for an odd total; reach: vec![false; half + 1] with reach[0] = true; for each x, for w in (x..=half).rev(): reach[w] |= reach[w - x]"
        )
    }

    /// LeetCode 300 — Longest Increasing Subsequence: `tails[k]` = smallest end of a run of k + 1.
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        todo!(
            "tails: Vec<i32>; for each x, k = tails.partition_point(|&t| t < x); push x if k == tails.len(), otherwise tails[k] = x"
        )
    }

    /// LeetCode 72 — Edit Distance: two rolling rows instead of the full table.
    pub fn min_distance(word1: String, word2: String) -> i32 {
        todo!(
            "compare as_bytes(); above = 0..=len2; for each letter of word1: row[0] = i + 1, then diagonal if equal, else 1 + min(diagonal, above, left); swap the rows"
        )
    }

    /// LeetCode 312 — Burst Balloons: interval DP over the balloon that bursts last.
    pub fn max_coins(nums: Vec<i32>) -> i32 {
        todo!(
            "pad with 1 on both sides; best[l][r] = coins for everything strictly between l and r; by growing width, maximise best[l][k] + best[k][r] + v[l] * v[k] * v[r]"
        )
    }

    /// LeetCode 309 — Best Time to Buy and Sell Stock with Cooldown: three states per day.
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        todo!(
            "(hold, sold, rest) = (i32::MIN, 0, 0); each day, from the old values: hold = max(hold, rest - p), sold = hold + p, rest = max(rest, sold)"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_partition_cases() {
        assert!(Solution::can_partition(vec![1, 5, 11, 5]));
        assert!(!Solution::can_partition(vec![1, 2, 3, 5])); // odd total
        assert!(!Solution::can_partition(vec![2, 2, 6])); // 5 would need an item twice
        assert!(Solution::can_partition(vec![3, 3]));
    }

    #[test]
    fn length_of_lis_cases() {
        assert_eq!(Solution::length_of_lis(vec![5, 2, 8, 6, 3, 6, 9, 7]), 4);
        assert_eq!(Solution::length_of_lis(vec![7, 7, 7]), 1);
        assert_eq!(Solution::length_of_lis(vec![3, 2, 1]), 1);
        assert_eq!(Solution::length_of_lis(vec![1, 2, 3]), 3);
    }

    #[test]
    fn min_distance_cases() {
        let distance = |a: &str, b: &str| Solution::min_distance(a.to_string(), b.to_string());
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("horse", "ros"), 3);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("abc", ""), 3);
        assert_eq!(distance("same", "same"), 0);
    }

    #[test]
    fn max_coins_cases() {
        assert_eq!(Solution::max_coins(vec![3, 1, 5, 8]), 167);
        assert_eq!(Solution::max_coins(vec![1, 5]), 10);
        assert_eq!(Solution::max_coins(vec![7]), 7);
    }

    #[test]
    fn max_profit_cases() {
        assert_eq!(Solution::max_profit(vec![1, 2, 3, 0, 2]), 3);
        assert_eq!(Solution::max_profit(vec![1]), 0);
        assert_eq!(Solution::max_profit(vec![5, 4, 3]), 0);
        assert_eq!(Solution::max_profit(vec![1, 4, 2, 7]), 6);
    }
}
