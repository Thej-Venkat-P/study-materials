//! DSA lesson 22 — Bit manipulation and math (exercises).
//!
//! The lesson is `08-dsa/22_bit_manipulation_and_math.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_22` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 136 — Single Number: XOR cancels every pair.
    pub fn single_number(nums: Vec<i32>) -> i32 {
        todo!("fold the numbers with ^, starting from 0")
    }

    /// LeetCode 191 — Number of 1 Bits, by hand (the built-in is `n.count_ones()`).
    pub fn hamming_weight(n: i32) -> i32 {
        todo!("cast to u32, then count how often x &= x - 1 runs before x is 0")
    }

    /// LeetCode 371 — Sum of Two Integers, without `+`.
    pub fn get_sum(a: i32, b: i32) -> i32 {
        todo!("loop: carry = (a & b) << 1, a ^= b, b = carry; stop when b is 0")
    }

    /// LeetCode 48 — Rotate Image: reverse the row order, then transpose.
    pub fn rotate(matrix: &mut Vec<Vec<i32>>) {
        todo!("reverse the rows, then swap matrix[r][c] with matrix[c][r] for c < r (split_at_mut)")
    }
}

/// `base^exp mod modulus` in O(log exp) multiplications (`modulus` ≥ 1).
pub fn mod_pow(base: u64, exp: u64, modulus: u64) -> u64 {
    todo!("square-and-multiply over the bits of exp, with u128 products")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_number_cases() {
        assert_eq!(Solution::single_number(vec![2, 2, 1]), 1);
        assert_eq!(Solution::single_number(vec![4, 1, 2, 1, 2]), 4);
        assert_eq!(Solution::single_number(vec![-7]), -7);
    }

    #[test]
    fn hamming_weight_cases() {
        assert_eq!(Solution::hamming_weight(0), 0);
        assert_eq!(Solution::hamming_weight(11), 3);
        assert_eq!(Solution::hamming_weight(128), 1);
        assert_eq!(Solution::hamming_weight(2_147_483_645), 30);
        assert_eq!(Solution::hamming_weight(-1), 32);
    }

    #[test]
    fn get_sum_cases() {
        assert_eq!(Solution::get_sum(1, 2), 3);
        assert_eq!(Solution::get_sum(-2, 3), 1);
        assert_eq!(Solution::get_sum(-12, -8), -20);
        assert_eq!(Solution::get_sum(5, -5), 0);
        assert_eq!(Solution::get_sum(i32::MAX, 1), i32::MIN); // wraps like `wrapping_add`
    }

    #[test]
    fn rotate_cases() {
        let mut m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        Solution::rotate(&mut m);
        assert_eq!(m, vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]]);
        let mut m = vec![vec![1, 2], vec![3, 4]];
        Solution::rotate(&mut m);
        assert_eq!(m, vec![vec![3, 1], vec![4, 2]]);
        let mut m = vec![vec![1]];
        Solution::rotate(&mut m);
        assert_eq!(m, vec![vec![1]]);
    }

    #[test]
    fn mod_pow_cases() {
        assert_eq!(mod_pow(3, 13, 1_000), 323); // 3^13 = 1_594_323
        assert_eq!(mod_pow(2, 10, 1_000_000_007), 1_024);
        assert_eq!(mod_pow(5, 0, 7), 1);
        assert_eq!(mod_pow(5, 0, 1), 0); // everything is 0 modulo 1
        assert_eq!(mod_pow(7, 1_000_000_006, 1_000_000_007), 1); // Fermat's little theorem
        assert_eq!(mod_pow(u64::MAX - 1, 2, u64::MAX), 1); // needs the u128 products
    }
}
