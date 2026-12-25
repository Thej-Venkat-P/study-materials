//! DSA lesson 01 — Complexity analysis (exercises).
//!
//! Lesson: `08-dsa/01_complexity_analysis.ipynb` ("In Rust" box). Replace each `todo!()` and run
//! `cargo test -p exercises dsa_01` from `09-rust/code`. Solutions: `solutions/src/dsa_01_complexity_analysis.rs`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 217 — Contains Duplicate: O(n) average time, O(n) space.
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        todo!("a HashSet; `insert` returns false when the value was already present")
    }

    /// LeetCode 509 — Fibonacci Number: O(n) time, O(1) space.
    pub fn fib(n: i32) -> i32 {
        todo!("two variables (a, b) = (b, a + b), n times")
    }

    /// LeetCode 1342 — Number of Steps to Reduce a Number to Zero: O(log num).
    pub fn number_of_steps(num: i32) -> i32 {
        todo!("halve when even, subtract 1 when odd; count the steps")
    }

    /// LeetCode 1512 — Number of Good Pairs: O(n) with a map of counts.
    pub fn num_identical_pairs(nums: Vec<i32>) -> i32 {
        todo!("HashMap of counts; add the count before incrementing it")
    }

    /// LeetCode 50 — Pow(x, n): O(log n) by squaring.
    pub fn my_pow(x: f64, n: i32) -> f64 {
        todo!("square the base and halve the exponent; work with |n| as i64")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_duplicate_cases() {
        assert!(Solution::contains_duplicate(vec![1, 2, 3, 1]));
        assert!(!Solution::contains_duplicate(vec![1, 2, 3, 4]));
        assert!(!Solution::contains_duplicate(vec![]));
        assert!(!Solution::contains_duplicate(vec![7]));
        assert!(Solution::contains_duplicate(vec![-1, -1]));
    }

    #[test]
    fn fib_cases() {
        assert_eq!(Solution::fib(0), 0);
        assert_eq!(Solution::fib(1), 1);
        assert_eq!(Solution::fib(2), 1);
        assert_eq!(Solution::fib(10), 55);
        assert_eq!(Solution::fib(30), 832_040);
    }

    #[test]
    fn number_of_steps_cases() {
        assert_eq!(Solution::number_of_steps(14), 6);
        assert_eq!(Solution::number_of_steps(8), 4);
        assert_eq!(Solution::number_of_steps(123), 12);
        assert_eq!(Solution::number_of_steps(0), 0);
        assert_eq!(Solution::number_of_steps(1), 1);
    }

    #[test]
    fn num_identical_pairs_cases() {
        assert_eq!(Solution::num_identical_pairs(vec![1, 2, 3, 1, 1, 3]), 4);
        assert_eq!(Solution::num_identical_pairs(vec![1, 1, 1, 1]), 6);
        assert_eq!(Solution::num_identical_pairs(vec![1, 2, 3]), 0);
        assert_eq!(Solution::num_identical_pairs(vec![5]), 0);
    }

    #[test]
    fn my_pow_cases() {
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
        assert!(close(Solution::my_pow(2.0, 10), 1024.0));
        assert!(close(Solution::my_pow(2.1, 3), 9.261));
        assert!(close(Solution::my_pow(2.0, -2), 0.25));
        assert!(close(Solution::my_pow(0.5, 0), 1.0));
        assert!(close(Solution::my_pow(-2.0, 3), -8.0));
        // i32::MIN: negating it in i32 would overflow; the answer underflows to 0.0
        assert_eq!(Solution::my_pow(2.0, i32::MIN), 0.0);
        assert!(close(Solution::my_pow(1.0, i32::MAX), 1.0));
    }
}
