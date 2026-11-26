//! DS lesson 02 — Vec and slices internals (reference solutions).

#![allow(clippy::needless_range_loop)] // index loops are the point in DSA code
#![allow(clippy::ptr_arg)] // LeetCode hands us `&mut Vec<_>`; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 283 — Move Zeroes: move every 0 to the end, keep the order of the others, in place.
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut write = 0;
        for read in 0..nums.len() {
            if nums[read] != 0 {
                nums.swap(write, read);
                write += 1;
            }
        }
    }

    /// LeetCode 189 — Rotate Array: rotate right by `k` steps, in place.
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        if nums.is_empty() {
            return;
        }
        let k = k as usize % nums.len();
        nums.rotate_right(k);
    }

    /// LeetCode 26 — Remove Duplicates from Sorted Array: keep the first of each value at the
    /// front, return how many distinct values there are.
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.is_empty() {
            return 0;
        }
        let mut write = 1;
        for read in 1..nums.len() {
            if nums[read] != nums[write - 1] {
                nums[write] = nums[read];
                write += 1;
            }
        }
        write as i32
    }

    /// LeetCode 167 — Two Sum II (sorted input): the 1-based indices of the pair summing to `target`.
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        if numbers.is_empty() {
            return vec![];
        }
        let (mut i, mut j) = (0, numbers.len() - 1);
        while i < j {
            let s = numbers[i] + numbers[j];
            if s == target {
                return vec![i as i32 + 1, j as i32 + 1];
            } else if s < target {
                i += 1;
            } else {
                j -= 1;
            }
        }
        vec![]
    }

    /// LeetCode 48 — Rotate Image: rotate a square matrix 90 degrees clockwise, in place.
    pub fn rotate_image(matrix: &mut Vec<Vec<i32>>) {
        let n = matrix.len();
        for i in 0..n {
            for j in (i + 1)..n {
                // `swap(&mut m[i][j], &mut m[j][i])` would borrow `matrix` twice: use a temporary.
                let tmp = matrix[i][j];
                matrix[i][j] = matrix[j][i];
                matrix[j][i] = tmp;
            }
        }
        for row in matrix.iter_mut() {
            row.reverse();
        }
    }
}

/// The largest sum of `k` consecutive items (a sliding window), or `None` if `k` is 0 or
/// larger than the slice. Sums are `i64` so they cannot overflow.
pub fn max_window_sum(nums: &[i32], k: usize) -> Option<i64> {
    if k == 0 || k > nums.len() {
        return None;
    }
    let mut sum: i64 = nums[..k].iter().map(|&x| x as i64).sum();
    let mut best = sum;
    for i in k..nums.len() {
        sum += nums[i] as i64 - nums[i - k] as i64;
        best = best.max(sum);
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_zeroes_cases() {
        let mut v = vec![0, 1, 0, 3, 12];
        Solution::move_zeroes(&mut v);
        assert_eq!(v, vec![1, 3, 12, 0, 0]);
        let mut v = vec![0];
        Solution::move_zeroes(&mut v);
        assert_eq!(v, vec![0]);
        let mut v: Vec<i32> = vec![];
        Solution::move_zeroes(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn rotate_cases() {
        let mut v = vec![1, 2, 3, 4, 5, 6, 7];
        Solution::rotate(&mut v, 3);
        assert_eq!(v, vec![5, 6, 7, 1, 2, 3, 4]);
        let mut v = vec![-1, -100, 3, 99];
        Solution::rotate(&mut v, 2);
        assert_eq!(v, vec![3, 99, -1, -100]);
        let mut v = vec![1, 2];
        Solution::rotate(&mut v, 5); // k larger than the length
        assert_eq!(v, vec![2, 1]);
        let mut v: Vec<i32> = vec![];
        Solution::rotate(&mut v, 3);
        assert!(v.is_empty());
    }

    #[test]
    fn remove_duplicates_cases() {
        let mut v = vec![1, 1, 2];
        let k = Solution::remove_duplicates(&mut v);
        assert_eq!(k, 2);
        assert_eq!(&v[..k as usize], &[1, 2]);
        let mut v = vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
        let k = Solution::remove_duplicates(&mut v);
        assert_eq!(k, 5);
        assert_eq!(&v[..k as usize], &[0, 1, 2, 3, 4]);
        let mut v: Vec<i32> = vec![];
        assert_eq!(Solution::remove_duplicates(&mut v), 0);
    }

    #[test]
    fn two_sum_sorted_cases() {
        assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![2, 3, 4], 6), vec![1, 3]);
        assert_eq!(Solution::two_sum(vec![-1, 0], -1), vec![1, 2]);
        assert_eq!(Solution::two_sum(vec![1, 2, 3], 100), Vec::<i32>::new());
        assert_eq!(Solution::two_sum(vec![], 1), Vec::<i32>::new());
    }

    #[test]
    fn rotate_image_cases() {
        let mut m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        Solution::rotate_image(&mut m);
        assert_eq!(m, vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]]);
        let mut m = vec![vec![1]];
        Solution::rotate_image(&mut m);
        assert_eq!(m, vec![vec![1]]);
        let mut m = vec![vec![5, 1], vec![2, 4]];
        Solution::rotate_image(&mut m);
        assert_eq!(m, vec![vec![2, 5], vec![4, 1]]);
    }

    #[test]
    fn max_window_sum_cases() {
        assert_eq!(max_window_sum(&[3, 1, 4, 1, 5, 9, 2, 6], 3), Some(17));
        assert_eq!(max_window_sum(&[-5, -2, -9], 2), Some(-7));
        assert_eq!(max_window_sum(&[1, 2], 3), None);
        assert_eq!(max_window_sum(&[1, 2], 0), None);
        assert_eq!(
            max_window_sum(&[i32::MAX, i32::MAX], 2),
            Some(2 * i32::MAX as i64)
        );
    }
}
