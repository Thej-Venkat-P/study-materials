//! DSA lesson 21 — Dynamic programming patterns (reference solutions).
//!
//! The lesson is `08-dsa/21_dynamic_programming_patterns.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_21` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 416 — Partition Equal Subset Sum: 0/1 knapsack, so the weights run backwards.
    pub fn can_partition(nums: Vec<i32>) -> bool {
        let total: i32 = nums.iter().sum();
        if total % 2 != 0 {
            return false;
        }
        let half = total as usize / 2;
        let mut reach = vec![false; half + 1];
        reach[0] = true;
        for x in nums {
            let x = x as usize;
            for w in (x..=half).rev() {
                reach[w] |= reach[w - x]; // still the value from before this item
            }
        }
        reach[half]
    }

    /// LeetCode 300 — Longest Increasing Subsequence: `tails[k]` = smallest end of a run of k + 1.
    pub fn length_of_lis(nums: Vec<i32>) -> i32 {
        let mut tails: Vec<i32> = Vec::new();
        for x in nums {
            let k = tails.partition_point(|&t| t < x); // bisect_left
            if k == tails.len() {
                tails.push(x);
            } else {
                tails[k] = x;
            }
        }
        tails.len() as i32
    }

    /// LeetCode 72 — Edit Distance: two rolling rows instead of the full table.
    pub fn min_distance(word1: String, word2: String) -> i32 {
        let (a, b) = (word1.as_bytes(), word2.as_bytes());
        let mut above: Vec<i32> = (0..=b.len() as i32).collect();
        let mut row = vec![0; b.len() + 1];
        for (i, x) in a.iter().enumerate() {
            row[0] = i as i32 + 1; // delete the first i + 1 letters
            for (j, y) in b.iter().enumerate() {
                row[j + 1] = if x == y {
                    above[j] // keep the letter
                } else {
                    1 + above[j].min(above[j + 1]).min(row[j]) // replace, delete, insert
                };
            }
            std::mem::swap(&mut above, &mut row); // the finished row becomes "above"
        }
        above[b.len()]
    }

    /// LeetCode 312 — Burst Balloons: interval DP over the balloon that bursts last.
    pub fn max_coins(nums: Vec<i32>) -> i32 {
        let mut v = vec![1];
        v.extend(nums);
        v.push(1);
        let n = v.len();
        let mut best = vec![vec![0; n]; n];
        for width in 2..n {
            for l in 0..n - width {
                let r = l + width;
                best[l][r] =
                    (l + 1..r) // k bursts last: its neighbours are then l and r
                        .map(|k| best[l][k] + best[k][r] + v[l] * v[k] * v[r])
                        .max()
                        .unwrap_or(0);
            }
        }
        best[0][n - 1]
    }

    /// LeetCode 309 — Best Time to Buy and Sell Stock with Cooldown: three states per day.
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let (mut hold, mut sold, mut rest) = (i32::MIN, 0, 0);
        for p in prices {
            (hold, sold, rest) = (hold.max(rest - p), hold + p, rest.max(sold));
        }
        sold.max(rest)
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
