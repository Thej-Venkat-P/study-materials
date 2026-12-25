//! DSA lesson 20 — Dynamic programming fundamentals (exercises).
//!
//! The lesson is `08-dsa/20_dynamic_programming_fundamentals.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_20` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures
#![allow(unused_imports)] // the imports are for your solutions

pub struct Solution;

impl Solution {
    /// LeetCode 70 — Climbing Stairs: top-down with a memo of `Option`s (`None` = not computed yet).
    pub fn climb_stairs(n: i32) -> i32 {
        todo!(
            "inner fn ways(n: usize, memo: &mut [Option<i32>]) -> i32: return 1 for n <= 1, return the stored value if it is Some, otherwise compute, store and return it"
        )
    }

    /// LeetCode 198 — House Robber: two rolling values instead of a table.
    pub fn rob(nums: Vec<i32>) -> i32 {
        todo!(
            "keep (two_back, one_back) = (0, 0); for every house: the new best is max(one_back, two_back + money); shift the pair"
        )
    }

    /// LeetCode 322 — Coin Change: `None` marks an amount that can't be made, so no sentinel is needed.
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        todo!(
            "fewest: Vec<Option<i32>> of length amount + 1 with fewest[0] = Some(0); for each amount a, take the minimum over the coins c <= a with a known fewest[a - c], plus 1"
        )
    }

    /// LeetCode 91 — Decode Ways: bytes instead of chars, two rolling values.
    pub fn num_decodings(s: String) -> i32 {
        todo!(
            "work on s.as_bytes(); (two_back, one_back) = (0, 1); a digit adds one_back unless it is b'0', and a pair 10..=26 adds two_back"
        )
    }

    /// LeetCode 139 — Word Break: `can[i]` says whether the first i bytes can be split into words.
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        todo!(
            "can: vec![false; n + 1] with can[0] = true; can[i] is true if some word w ends the prefix s[..i] and can[i - w.len()] is true"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn climb_stairs_cases() {
        assert_eq!(Solution::climb_stairs(1), 1);
        assert_eq!(Solution::climb_stairs(2), 2);
        assert_eq!(Solution::climb_stairs(5), 8);
        assert_eq!(Solution::climb_stairs(45), 1_836_311_903); // the largest n that LeetCode allows
    }

    #[test]
    fn rob_cases() {
        assert_eq!(Solution::rob(vec![6, 2, 3, 9, 4, 8]), 23);
        assert_eq!(Solution::rob(vec![2, 1, 1, 2]), 4);
        assert_eq!(Solution::rob(vec![5]), 5);
        assert_eq!(Solution::rob(vec![0, 0]), 0);
    }

    #[test]
    fn coin_change_cases() {
        assert_eq!(Solution::coin_change(vec![1, 3, 4], 6), 2);
        assert_eq!(Solution::coin_change(vec![2], 3), -1);
        assert_eq!(Solution::coin_change(vec![1], 0), 0);
        assert_eq!(Solution::coin_change(vec![i32::MAX], 2), -1);
    }

    #[test]
    fn num_decodings_cases() {
        let ways = |s: &str| Solution::num_decodings(s.to_string());
        assert_eq!(ways("226"), 3);
        assert_eq!(ways("12106"), 2);
        assert_eq!(ways("06"), 0);
        assert_eq!(ways("30"), 0);
        assert_eq!(ways("27"), 1);
    }

    #[test]
    fn word_break_cases() {
        let can = |s: &str, words: &[&str]| {
            Solution::word_break(s.to_string(), words.iter().map(|w| w.to_string()).collect())
        };
        assert!(can(
            "nowhereto",
            &["no", "now", "her", "here", "where", "to"]
        ));
        assert!(!can("nowhereto", &["now", "her", "to"]));
        assert!(can("aaaa", &["aaa", "aa"]));
        assert!(!can("ab", &["b"]));
    }
}
