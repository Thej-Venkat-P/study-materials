//! DSA lesson 07 — Sorting algorithms (reference solutions).
//!
//! The lesson is `08-dsa/07_sorting_algorithms.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_07` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 912 — Sort an Array, by merge sort written by hand (O(n log n), stable).
    pub fn sort_array(nums: Vec<i32>) -> Vec<i32> {
        if nums.len() <= 1 {
            return nums;
        }
        let mid = nums.len() / 2;
        let left = Self::sort_array(nums[..mid].to_vec());
        let right = Self::sort_array(nums[mid..].to_vec());
        let mut out = Vec::with_capacity(nums.len());
        let (mut i, mut j) = (0, 0);
        while i < left.len() && j < right.len() {
            if left[i] <= right[j] {
                // `<=` takes the left item on ties: stable
                out.push(left[i]);
                i += 1;
            } else {
                out.push(right[j]);
                j += 1;
            }
        }
        out.extend_from_slice(&left[i..]);
        out.extend_from_slice(&right[j..]);
        out
    }

    /// LeetCode 179 — Largest Number: order by "which concatenation is bigger".
    pub fn largest_number(nums: Vec<i32>) -> String {
        let mut strs: Vec<String> = nums.iter().map(|n| n.to_string()).collect();
        strs.sort_by(|a, b| format!("{b}{a}").cmp(&format!("{a}{b}")));
        if strs[0] == "0" {
            return "0".to_string();
        }
        strs.concat()
    }

    /// LeetCode 215 — Kth Largest Element in an Array: quickselect via `select_nth_unstable`.
    pub fn find_kth_largest(mut nums: Vec<i32>, k: i32) -> i32 {
        let idx = nums.len() - k as usize;
        *nums.select_nth_unstable(idx).1
    }

    /// LeetCode 1122 — Relative Sort Array, by counting sort (values are in `0..=1000`).
    pub fn relative_sort_array(arr1: Vec<i32>, arr2: Vec<i32>) -> Vec<i32> {
        let mut counts = [0usize; 1001];
        for &x in &arr1 {
            counts[x as usize] += 1;
        }
        let mut out = Vec::with_capacity(arr1.len());
        for &x in &arr2 {
            out.extend(std::iter::repeat_n(x, counts[x as usize]));
            counts[x as usize] = 0;
        }
        for (value, &count) in counts.iter().enumerate() {
            out.extend(std::iter::repeat_n(value as i32, count));
        }
        out
    }

    /// LeetCode 791 — Custom Sort String; characters missing from `order` go last, in input order.
    pub fn custom_sort_string(order: String, s: String) -> String {
        let mut rank = [usize::MAX; 26];
        for (i, b) in order.bytes().enumerate() {
            rank[(b - b'a') as usize] = i;
        }
        let mut bytes = s.into_bytes();
        bytes.sort_by_key(|&b| rank[(b - b'a') as usize]); // stable: ties keep input order
        String::from_utf8(bytes).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_array_cases() {
        assert_eq!(Solution::sort_array(vec![5, 2, 3, 1]), vec![1, 2, 3, 5]);
        assert_eq!(
            Solution::sort_array(vec![5, 1, 1, 2, 0, 0]),
            vec![0, 0, 1, 1, 2, 5]
        );
        assert_eq!(Solution::sort_array(vec![]), Vec::<i32>::new());
        assert_eq!(Solution::sort_array(vec![1]), vec![1]);
        assert_eq!(
            Solution::sort_array(vec![-3, 10, -3, 0]),
            vec![-3, -3, 0, 10]
        );
    }

    #[test]
    fn largest_number_cases() {
        assert_eq!(Solution::largest_number(vec![10, 2]), "210");
        assert_eq!(Solution::largest_number(vec![3, 30, 34, 5, 9]), "9534330");
        assert_eq!(Solution::largest_number(vec![0, 0]), "0");
        assert_eq!(Solution::largest_number(vec![1]), "1");
        assert_eq!(Solution::largest_number(vec![432, 43243]), "43243432");
    }

    #[test]
    fn find_kth_largest_cases() {
        assert_eq!(Solution::find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
        assert_eq!(
            Solution::find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4),
            4
        );
        assert_eq!(Solution::find_kth_largest(vec![1], 1), 1);
        assert_eq!(Solution::find_kth_largest(vec![7, 7, 7], 2), 7);
    }

    #[test]
    fn relative_sort_array_cases() {
        assert_eq!(
            Solution::relative_sort_array(
                vec![2, 3, 1, 3, 2, 4, 6, 7, 9, 2, 19],
                vec![2, 1, 4, 3, 9, 6]
            ),
            vec![2, 2, 2, 1, 4, 3, 3, 9, 6, 7, 19]
        );
        assert_eq!(
            Solution::relative_sort_array(vec![28, 6, 22, 8, 44, 17], vec![22, 28, 8, 6]),
            vec![22, 28, 8, 6, 17, 44]
        );
        assert_eq!(Solution::relative_sort_array(vec![1], vec![1]), vec![1]);
        assert_eq!(
            Solution::relative_sort_array(vec![5, 3, 5], vec![7]),
            vec![3, 5, 5]
        );
    }

    #[test]
    fn custom_sort_string_cases() {
        let sort =
            |order: &str, s: &str| Solution::custom_sort_string(order.to_string(), s.to_string());
        assert_eq!(sort("cba", "abcd"), "cbad");
        assert_eq!(sort("bcafg", "abcd"), "bcad");
        assert_eq!(sort("xyz", "hello"), "hello");
        assert_eq!(sort("kqep", "pekeq"), "kqeep");
    }
}
