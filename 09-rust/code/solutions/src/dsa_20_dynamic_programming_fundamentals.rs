//! DSA lesson 20 — Dynamic programming fundamentals (reference solutions).
//!
//! The lesson is `08-dsa/20_dynamic_programming_fundamentals.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_20` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 70 — Climbing Stairs: top-down with a memo of `Option`s (`None` = not computed yet).
    pub fn climb_stairs(n: i32) -> i32 {
        fn ways(n: usize, memo: &mut [Option<i32>]) -> i32 {
            if n <= 1 {
                return 1;
            }
            if let Some(known) = memo[n] {
                return known;
            }
            let answer = ways(n - 1, memo) + ways(n - 2, memo);
            memo[n] = Some(answer);
            answer
        }
        ways(n as usize, &mut vec![None; n as usize + 1])
    }

    /// LeetCode 198 — House Robber: two rolling values instead of a table.
    pub fn rob(nums: Vec<i32>) -> i32 {
        let (mut two_back, mut one_back) = (0, 0);
        for money in nums {
            (two_back, one_back) = (one_back, one_back.max(two_back + money));
        }
        one_back
    }

    /// LeetCode 322 — Coin Change: `None` marks an amount that can't be made, so no sentinel is needed.
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let mut fewest: Vec<Option<i32>> = vec![None; amount + 1];
        fewest[0] = Some(0);
        for a in 1..=amount {
            fewest[a] = coins
                .iter()
                .filter_map(|&c| a.checked_sub(c as usize)) // skips coins larger than a
                .filter_map(|rest| fewest[rest]) // skips amounts that can't be made
                .min()
                .map(|k| k + 1);
        }
        fewest[amount].unwrap_or(-1)
    }

    /// LeetCode 91 — Decode Ways: bytes instead of chars, two rolling values.
    pub fn num_decodings(s: String) -> i32 {
        let s = s.as_bytes();
        let (mut two_back, mut one_back) = (0, 1); // one_back: the empty prefix has one decoding
        for i in 0..s.len() {
            let mut ways = 0;
            if s[i] != b'0' {
                ways += one_back; // the last letter uses one digit
            }
            if i > 0 && matches!(&s[i - 1..=i], [b'1', _] | [b'2', b'0'..=b'6']) {
                ways += two_back; // the last letter uses two digits, 10 to 26
            }
            (two_back, one_back) = (one_back, ways);
        }
        one_back
    }

    /// LeetCode 139 — Word Break: `can[i]` says whether the first i bytes can be split into words.
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        let mut can = vec![false; s.len() + 1];
        can[0] = true;
        for i in 1..=s.len() {
            can[i] = word_dict
                .iter()
                .any(|w| s[..i].ends_with(w.as_str()) && can[i - w.len()]);
        }
        can[s.len()]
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
