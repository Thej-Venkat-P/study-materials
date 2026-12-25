//! DSA lesson 04 — Two pointers (reference solutions).
//!
//! Lesson: `08-dsa/04_two_pointers.ipynb` ("In Rust" box). Run: `cargo test -p solutions dsa_04`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cmp::Ordering;

pub struct Solution;

impl Solution {
    /// LeetCode 167 — Two Sum II: opposite ends on a sorted array, 1-based answer.
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let (mut left, mut right) = (0, numbers.len().saturating_sub(1));
        while left < right {
            match (numbers[left] + numbers[right]).cmp(&target) {
                Ordering::Equal => return vec![left as i32 + 1, right as i32 + 1],
                Ordering::Less => left += 1,
                Ordering::Greater => right -= 1, // right > left >= 0, so no underflow
            }
        }
        vec![]
    }

    /// LeetCode 15 — 3Sum: sort, fix the first value, opposite ends on the rest; O(n²).
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        nums.sort_unstable();
        let n = nums.len();
        let mut out = Vec::new();
        for i in 0..n.saturating_sub(2) {
            if i > 0 && nums[i] == nums[i - 1] {
                continue; // same first value → same triplets again
            }
            if nums[i] > 0 {
                break; // the smallest value is positive: no sum can be 0
            }
            let (mut left, mut right) = (i + 1, n - 1);
            while left < right {
                match (nums[i] + nums[left] + nums[right]).cmp(&0) {
                    Ordering::Less => left += 1,
                    Ordering::Greater => right -= 1,
                    Ordering::Equal => {
                        out.push(vec![nums[i], nums[left], nums[right]]);
                        left += 1;
                        right -= 1;
                        while left < right && nums[left] == nums[left - 1] {
                            left += 1; // skip duplicate second values
                        }
                    }
                }
            }
        }
        out
    }

    /// LeetCode 11 — Container With Most Water: move the shorter line inward; O(n).
    pub fn max_area(height: Vec<i32>) -> i32 {
        let (mut left, mut right) = (0, height.len().saturating_sub(1));
        let mut best = 0;
        while left < right {
            let h = height[left].min(height[right]);
            best = best.max(h * (right - left) as i32);
            if height[left] < height[right] {
                left += 1;
            } else {
                right -= 1;
            }
        }
        best
    }

    /// LeetCode 75 — Sort Colors: Dutch national flag with an EXCLUSIVE `high`.
    pub fn sort_colors(nums: &mut Vec<i32>) {
        // `high = len - 1` would underflow on an empty vector; `nums[high..]` holds the 2s
        let (mut low, mut mid, mut high) = (0, 0, nums.len());
        while mid < high {
            match nums[mid] {
                0 => {
                    nums.swap(low, mid);
                    low += 1;
                    mid += 1;
                }
                1 => mid += 1,
                _ => {
                    high -= 1;
                    nums.swap(mid, high);
                }
            }
        }
    }

    /// LeetCode 42 — Trapping Rain Water: opposite ends with running maxima; O(n), O(1) space.
    pub fn trap(height: Vec<i32>) -> i32 {
        if height.is_empty() {
            return 0; // `len() - 1` below would underflow
        }
        let (mut left, mut right) = (0, height.len() - 1);
        let (mut left_max, mut right_max, mut water) = (0, 0, 0);
        while left < right {
            if height[left] < height[right] {
                left_max = left_max.max(height[left]);
                water += left_max - height[left];
                left += 1;
            } else {
                right_max = right_max.max(height[right]);
                water += right_max - height[right];
                right -= 1;
            }
        }
        water
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_sorted_cases() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![2, 3, 4], 6), vec![1, 3]);
        assert_eq!(Solution::two_sum(vec![-1, 0], -1), vec![1, 2]);
        let nums = vec![1, 4, 6, 7, 9, 12, 15, 18, 21, 25];
        assert_eq!(Solution::two_sum(nums, 24), vec![3, 8]);
    }

    #[test]
    fn three_sum_cases() {
        let sorted = |mut v: Vec<Vec<i32>>| {
            v.sort();
            v
        };
        let got = sorted(Solution::three_sum(vec![-1, 0, 1, 2, -1, -4]));
        assert_eq!(got, vec![vec![-1, -1, 2], vec![-1, 0, 1]]);
        assert!(Solution::three_sum(vec![0, 1, 1]).is_empty());
        assert_eq!(Solution::three_sum(vec![0, 0, 0]), vec![vec![0, 0, 0]]);
        assert_eq!(
            Solution::three_sum(vec![-2, 0, 0, 2, 2]),
            vec![vec![-2, 0, 2]]
        );
        assert!(Solution::three_sum(vec![]).is_empty());
    }

    #[test]
    fn max_area_cases() {
        assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
        assert_eq!(Solution::max_area(vec![1, 1]), 1);
        assert_eq!(Solution::max_area(vec![4, 3, 2, 1, 4]), 16);
        assert_eq!(Solution::max_area(vec![1, 2, 1]), 2);
    }

    #[test]
    fn sort_colors_cases() {
        let cases = [
            (vec![2, 0, 2, 1, 1, 0], vec![0, 0, 1, 1, 2, 2]),
            (vec![2, 0, 1], vec![0, 1, 2]),
            (vec![], vec![]),
            (vec![1], vec![1]),
            (vec![2, 2, 0, 0], vec![0, 0, 2, 2]),
        ];
        for (mut nums, want) in cases {
            Solution::sort_colors(&mut nums);
            assert_eq!(nums, want);
        }
    }

    #[test]
    fn trap_cases() {
        assert_eq!(Solution::trap(vec![0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
        assert_eq!(Solution::trap(vec![4, 2, 0, 3, 2, 5]), 9);
        assert_eq!(Solution::trap(vec![]), 0);
        assert_eq!(Solution::trap(vec![3]), 0);
        assert_eq!(Solution::trap(vec![1, 2, 3]), 0);
    }
}
