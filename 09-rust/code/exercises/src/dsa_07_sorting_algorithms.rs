//! DSA lesson 07 — Sorting algorithms (exercises).
//!
//! The lesson is `08-dsa/07_sorting_algorithms.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_07` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 912 — Sort an Array, by merge sort written by hand (O(n log n), stable).
    pub fn sort_array(nums: Vec<i32>) -> Vec<i32> {
        todo!(
            "merge sort: split at len / 2, sort both halves recursively, merge with two indexes (<= keeps it stable)"
        )
    }

    /// LeetCode 179 — Largest Number: order by "which concatenation is bigger".
    pub fn largest_number(nums: Vec<i32>) -> String {
        todo!(
            "to_string every number, then sort_by comparing format!(\"{{b}}{{a}}\") with format!(\"{{a}}{{b}}\"); all zeros → \"0\""
        )
    }

    /// LeetCode 215 — Kth Largest Element in an Array: quickselect via `select_nth_unstable`.
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        todo!("the k-th largest is index len - k in ascending order: select_nth_unstable(len - k)")
    }

    /// LeetCode 1122 — Relative Sort Array, by counting sort (values are in `0..=1000`).
    pub fn relative_sort_array(arr1: Vec<i32>, arr2: Vec<i32>) -> Vec<i32> {
        todo!(
            "counting sort: counts[0..=1000], emit arr2's values in its order, then the rest ascending"
        )
    }

    /// LeetCode 791 — Custom Sort String; characters missing from `order` go last, in input order.
    pub fn custom_sort_string(order: String, s: String) -> String {
        todo!(
            "rank[letter] = position in order (usize::MAX if absent), then a stable sort_by_key on the bytes"
        )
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
