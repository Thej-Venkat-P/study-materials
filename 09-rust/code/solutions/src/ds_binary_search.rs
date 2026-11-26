//! DS lesson 03 — Binary search and sorted vecs (reference solutions).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

/// First index whose item is `>= target` (Python's `bisect_left`); `a.len()` if there is none.
pub fn lower_bound(a: &[i32], target: i32) -> usize {
    a.partition_point(|&x| x < target)
}

/// First index whose item is `> target` (Python's `bisect_right`); `a.len()` if there is none.
pub fn upper_bound(a: &[i32], target: i32) -> usize {
    a.partition_point(|&x| x <= target)
}

impl Solution {
    /// LeetCode 35 — Search Insert Position: index of `target`, or where it would be inserted.
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        lower_bound(&nums, target) as i32
    }

    /// LeetCode 34 — first and last index of `target`, or `[-1, -1]`.
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let lo = lower_bound(&nums, target);
        let hi = upper_bound(&nums, target);
        if lo == hi {
            vec![-1, -1]
        } else {
            vec![lo as i32, hi as i32 - 1]
        }
    }

    /// LeetCode 69 — Sqrt(x): the integer square root, by binary search on the answer.
    pub fn my_sqrt(x: i32) -> i32 {
        let x = x as i64;
        // Invariant: lo * lo <= x, and hi * hi > x (half-open search on [0, x + 1)).
        let (mut lo, mut hi) = (0i64, x + 1);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if mid * mid <= x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo as i32
    }

    /// LeetCode 875 — Koko Eating Bananas: the smallest speed that finishes within `h` hours.
    pub fn min_eating_speed(piles: Vec<i32>, h: i32) -> i32 {
        let hours =
            |speed: i64| -> i64 { piles.iter().map(|&p| (p as i64 + speed - 1) / speed).sum() };
        let (mut lo, mut hi) = (1i64, piles.iter().copied().max().unwrap_or(1) as i64);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if hours(mid) <= h as i64 {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
    }

    /// LeetCode 33 — Search in Rotated Sorted Array (distinct values): index or -1.
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut lo, mut hi) = (0usize, nums.len()); // half-open [lo, hi): hi - 1 never underflows
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] == target {
                return mid as i32;
            }
            if nums[lo] <= nums[mid] {
                // the left part [lo, mid] is sorted
                if nums[lo] <= target && target < nums[mid] {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            } else if nums[mid] < target && target <= nums[hi - 1] {
                // the right part [mid, hi) is sorted
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_match_bisect() {
        let a = [1, 2, 4, 4, 4, 7, 9];
        let expected = [
            (0, 0, 0),
            (1, 0, 1),
            (3, 2, 2),
            (4, 2, 5),
            (8, 6, 6),
            (9, 6, 7),
            (10, 7, 7),
        ];
        for (t, lo, hi) in expected {
            assert_eq!(lower_bound(&a, t), lo, "lower_bound({t})");
            assert_eq!(upper_bound(&a, t), hi, "upper_bound({t})");
        }
        assert_eq!(lower_bound(&[], 5), 0);
        assert_eq!(upper_bound(&[], 5), 0);
    }

    #[test]
    fn search_insert_cases() {
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 5), 2);
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 2), 1);
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 7), 4);
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 0), 0);
        assert_eq!(Solution::search_insert(vec![], 3), 0);
    }

    #[test]
    fn search_range_cases() {
        assert_eq!(
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8),
            vec![3, 4]
        );
        assert_eq!(
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6),
            vec![-1, -1]
        );
        assert_eq!(Solution::search_range(vec![], 0), vec![-1, -1]);
        assert_eq!(Solution::search_range(vec![2, 2, 2], 2), vec![0, 2]);
        assert_eq!(Solution::search_range(vec![1], 1), vec![0, 0]);
    }

    #[test]
    fn my_sqrt_cases() {
        assert_eq!(Solution::my_sqrt(0), 0);
        assert_eq!(Solution::my_sqrt(1), 1);
        assert_eq!(Solution::my_sqrt(8), 2);
        assert_eq!(Solution::my_sqrt(16), 4);
        assert_eq!(Solution::my_sqrt(i32::MAX), 46340); // 46341 squared does not fit in i32
    }

    #[test]
    fn koko_cases() {
        assert_eq!(Solution::min_eating_speed(vec![3, 6, 7, 11], 8), 4);
        assert_eq!(Solution::min_eating_speed(vec![30, 11, 23, 4, 20], 5), 30);
        assert_eq!(Solution::min_eating_speed(vec![30, 11, 23, 4, 20], 6), 23);
        assert_eq!(
            Solution::min_eating_speed(vec![1_000_000_000], 2),
            500_000_000
        );
    }

    #[test]
    fn rotated_search_cases() {
        let a = vec![4, 5, 6, 7, 0, 1, 2];
        assert_eq!(Solution::search(a.clone(), 0), 4);
        assert_eq!(Solution::search(a.clone(), 3), -1);
        for (i, &x) in a.iter().enumerate() {
            assert_eq!(Solution::search(a.clone(), x), i as i32);
        }
        assert_eq!(Solution::search(vec![1], 0), -1);
        assert_eq!(Solution::search(vec![1], 1), 0);
        assert_eq!(Solution::search(vec![3, 1], 1), 1);
        assert_eq!(Solution::search(vec![], 1), -1);
    }
}
