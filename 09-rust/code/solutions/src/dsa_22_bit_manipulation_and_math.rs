//! DSA lesson 22 — Bit manipulation and math (reference solutions).
//!
//! The lesson is `08-dsa/22_bit_manipulation_and_math.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_22` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 136 — Single Number: XOR cancels every pair.
    pub fn single_number(nums: Vec<i32>) -> i32 {
        nums.into_iter().fold(0, |acc, x| acc ^ x)
    }

    /// LeetCode 191 — Number of 1 Bits, by hand (the built-in is `n.count_ones()`).
    pub fn hamming_weight(n: i32) -> i32 {
        let mut x = n as u32; // same 32 bits, but shifts and `- 1` behave
        let mut count = 0;
        while x != 0 {
            x &= x - 1; // clear the lowest set bit
            count += 1;
        }
        count
    }

    /// LeetCode 371 — Sum of Two Integers, without `+`.
    pub fn get_sum(a: i32, b: i32) -> i32 {
        let (mut a, mut b) = (a, b);
        while b != 0 {
            let carry = (a & b) << 1; // bits shifted past the top simply fall off
            a ^= b; // add without carrying
            b = carry;
        }
        a
    }

    /// LeetCode 48 — Rotate Image: reverse the row order, then transpose.
    pub fn rotate(matrix: &mut Vec<Vec<i32>>) {
        matrix.reverse();
        for r in 1..matrix.len() {
            let (above, below) = matrix.split_at_mut(r); // rows 0..r and rows r.. as two borrows
            for (c, row) in above.iter_mut().enumerate() {
                std::mem::swap(&mut row[r], &mut below[0][c]);
            }
        }
    }
}

/// `base^exp mod modulus` in O(log exp) multiplications (`modulus` ≥ 1).
pub fn mod_pow(base: u64, exp: u64, modulus: u64) -> u64 {
    let m = modulus as u128; // products of two u64 values need 128 bits
    let (mut base, mut exp, mut result) = (base as u128 % m, exp, 1 % m);
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % m; // this bit of the exponent is set
        }
        base = base * base % m; // base^1, base^2, base^4, base^8, …
        exp >>= 1;
    }
    result as u64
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
