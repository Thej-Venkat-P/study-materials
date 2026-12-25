//! DSA lesson 19 — Greedy algorithms (exercises).
//!
//! The lesson is `08-dsa/19_greedy_algorithms.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_19` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures
#![allow(unused_imports)] // the imports are for your solutions

use std::collections::BTreeMap;

pub struct Solution;

impl Solution {
    /// LeetCode 55 — Jump Game: remember only the farthest reachable index.
    pub fn can_jump(nums: Vec<i32>) -> bool {
        todo!(
            "keep reach = 0; if i > reach return false; otherwise reach = max(reach, i + nums[i] as usize)"
        )
    }

    /// LeetCode 45 — Jump Game II: breadth-first levels over the indexes, without a queue.
    pub fn jump(nums: Vec<i32>) -> i32 {
        todo!(
            "for every index except the last: farthest = max(farthest, i + x); when i == level_end, count one jump and set level_end = farthest"
        )
    }

    /// LeetCode 134 — Gas Station: restart after the station where the tank went negative.
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        todo!(
            "zip gas and cost; add gas - cost to total and tank; if tank < 0, start = i + 1 and tank = 0; return -1 if total < 0"
        )
    }

    /// LeetCode 763 — Partition Labels: a part ends where the last copy of all its letters lies.
    pub fn partition_labels(s: String) -> Vec<i32> {
        todo!(
            "last: [usize; 26] with the last index of every letter; end = max(end, last[letter]); when i == end, close the part"
        )
    }

    /// LeetCode 846 — Hand of Straights: the smallest card must start a group.
    pub fn is_n_straight_hand(hand: Vec<i32>, group_size: i32) -> bool {
        todo!(
            "BTreeMap card -> count; while first_key_value() gives (first, k): take k copies of first, first + 1, … (group_size cards), remove a card when its count reaches 0, return false if one is missing"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_jump_cases() {
        assert!(Solution::can_jump(vec![2, 3, 1, 1, 4]));
        assert!(!Solution::can_jump(vec![3, 2, 1, 0, 4]));
        assert!(Solution::can_jump(vec![0]));
        assert!(!Solution::can_jump(vec![0, 1]));
    }

    #[test]
    fn jump_cases() {
        assert_eq!(Solution::jump(vec![2, 3, 1, 1, 4]), 2);
        assert_eq!(Solution::jump(vec![2, 3, 1, 1, 4, 2, 1, 1, 1]), 3);
        assert_eq!(Solution::jump(vec![0]), 0);
        assert_eq!(Solution::jump(vec![5, 1, 1]), 1);
    }

    #[test]
    fn can_complete_circuit_cases() {
        let start = Solution::can_complete_circuit(vec![3, 1, 4, 5, 2, 6], vec![4, 3, 2, 4, 6, 2]);
        assert_eq!(start, 5);
        assert_eq!(
            Solution::can_complete_circuit(vec![2, 3, 4], vec![3, 4, 3]),
            -1
        );
        assert_eq!(Solution::can_complete_circuit(vec![5], vec![4]), 0);
    }

    #[test]
    fn partition_labels_cases() {
        let parts = |s: &str| Solution::partition_labels(s.to_string());
        assert_eq!(parts("cabcadedffgf"), vec![5, 3, 4]);
        assert_eq!(parts("abc"), vec![1, 1, 1]);
        assert_eq!(parts("abca"), vec![4]);
        assert_eq!(parts("a"), vec![1]);
    }

    #[test]
    fn is_n_straight_hand_cases() {
        let cards = vec![1, 2, 3, 6, 2, 3, 4, 7, 8];
        assert!(Solution::is_n_straight_hand(cards, 3));
        assert!(!Solution::is_n_straight_hand(vec![1, 2, 3, 4, 5], 4));
        assert!(Solution::is_n_straight_hand(vec![1, 1, 2, 2], 2));
        assert!(!Solution::is_n_straight_hand(vec![1, 1, 2, 3], 2));
        assert!(Solution::is_n_straight_hand(vec![9, 5], 1));
    }
}
