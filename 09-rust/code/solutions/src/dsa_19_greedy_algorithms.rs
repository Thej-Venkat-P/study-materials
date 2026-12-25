//! DSA lesson 19 — Greedy algorithms (reference solutions).
//!
//! The lesson is `08-dsa/19_greedy_algorithms.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_19` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::BTreeMap;

pub struct Solution;

impl Solution {
    /// LeetCode 55 — Jump Game: remember only the farthest reachable index.
    pub fn can_jump(nums: Vec<i32>) -> bool {
        let mut reach = 0;
        for (i, &x) in nums.iter().enumerate() {
            if i > reach {
                return false; // nothing before i can get here
            }
            reach = reach.max(i + x as usize);
        }
        true
    }

    /// LeetCode 45 — Jump Game II: breadth-first levels over the indexes, without a queue.
    pub fn jump(nums: Vec<i32>) -> i32 {
        let (mut jumps, mut level_end, mut farthest) = (0, 0, 0);
        for (i, &x) in nums[..nums.len() - 1].iter().enumerate() {
            farthest = farthest.max(i + x as usize);
            if i == level_end {
                jumps += 1; // everything beyond this index needs one more jump
                level_end = farthest;
            }
        }
        jumps
    }

    /// LeetCode 134 — Gas Station: restart after the station where the tank went negative.
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        let (mut total, mut tank, mut start) = (0, 0, 0);
        for (i, (g, c)) in gas.iter().zip(&cost).enumerate() {
            total += g - c;
            tank += g - c;
            if tank < 0 {
                start = i + 1; // no station up to i can be the start
                tank = 0;
            }
        }
        if total < 0 { -1 } else { start as i32 }
    }

    /// LeetCode 763 — Partition Labels: a part ends where the last copy of all its letters lies.
    pub fn partition_labels(s: String) -> Vec<i32> {
        let mut last = [0; 26];
        for (i, b) in s.bytes().enumerate() {
            last[(b - b'a') as usize] = i;
        }
        let (mut start, mut end) = (0, 0);
        let mut parts = Vec::new();
        for (i, b) in s.bytes().enumerate() {
            end = end.max(last[(b - b'a') as usize]);
            if i == end {
                parts.push((end - start + 1) as i32);
                start = i + 1;
            }
        }
        parts
    }

    /// LeetCode 846 — Hand of Straights: the smallest card must start a group.
    pub fn is_n_straight_hand(hand: Vec<i32>, group_size: i32) -> bool {
        if !hand.len().is_multiple_of(group_size as usize) {
            return false;
        }
        let mut counts: BTreeMap<i32, i32> = BTreeMap::new();
        for card in hand {
            *counts.entry(card).or_insert(0) += 1;
        }
        while let Some((&first, &k)) = counts.first_key_value() {
            // k copies of the smallest card: they must start k groups
            for card in first..first + group_size {
                match counts.get_mut(&card) {
                    Some(count) if *count > k => *count -= k,
                    Some(count) if *count == k => {
                        counts.remove(&card);
                    }
                    _ => return false, // too few copies of a card that we need
                }
            }
        }
        true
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
