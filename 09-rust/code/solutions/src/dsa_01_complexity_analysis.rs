//! DSA lesson 01 — Complexity analysis (reference solutions).
//!
//! Lesson: `08-dsa/01_complexity_analysis.ipynb` ("In Rust" box). Run: `cargo test -p solutions dsa_01`.

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    /// LeetCode 217 — Contains Duplicate: O(n) average time, O(n) space.
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        let mut seen = HashSet::with_capacity(nums.len());
        // `insert` returns false if the value was already there
        nums.into_iter().any(|x| !seen.insert(x))
    }

    /// LeetCode 509 — Fibonacci Number: O(n) time, O(1) space.
    pub fn fib(n: i32) -> i32 {
        let (mut a, mut b) = (0, 1);
        for _ in 0..n {
            (a, b) = (b, a + b);
        }
        a
    }

    /// LeetCode 1342 — Number of Steps to Reduce a Number to Zero: O(log num).
    pub fn number_of_steps(num: i32) -> i32 {
        let (mut num, mut steps) = (num, 0);
        while num > 0 {
            num = if num % 2 == 0 { num / 2 } else { num - 1 };
            steps += 1;
        }
        steps
    }

    /// LeetCode 1512 — Number of Good Pairs: O(n) with a map of counts.
    pub fn num_identical_pairs(nums: Vec<i32>) -> i32 {
        let mut seen: HashMap<i32, i32> = HashMap::new();
        let mut pairs = 0;
        for x in nums {
            let count = seen.entry(x).or_insert(0);
            pairs += *count; // x pairs with every earlier equal value
            *count += 1;
        }
        pairs
    }

    /// LeetCode 50 — Pow(x, n): O(log n) by squaring.
    pub fn my_pow(x: f64, n: i32) -> f64 {
        let mut e = (n as i64).abs(); // i64: -i32::MIN does not fit in i32
        let (mut base, mut result) = (x, 1.0);
        while e > 0 {
            if e % 2 == 1 {
                result *= base;
            }
            base *= base;
            e /= 2;
        }
        if n < 0 { 1.0 / result } else { result }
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
