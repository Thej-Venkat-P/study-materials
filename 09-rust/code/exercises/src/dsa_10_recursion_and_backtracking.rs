//! DSA lesson 10 — Recursion and backtracking (exercises).
//!
//! The lesson is `08-dsa/10_recursion_and_backtracking.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_10` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 78 — Subsets: every node of the decision tree is a subset.
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!(
            "inner fn backtrack(nums, start, path: &mut Vec<i32>, res): push path.clone(), then for i in start.. push, recurse with i + 1, pop"
        )
    }

    /// LeetCode 46 — Permutations: any unused item may come next.
    pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!(
            "a used: Vec<bool> flag per position; record when path.len() == nums.len(); undo both path and used after the call"
        )
    }

    /// LeetCode 39 — Combination Sum: sorted candidates, reuse allowed, prune with `break`.
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        todo!(
            "sort first; recurse with the same index i (reuse allowed) and remaining - c; break as soon as c > remaining"
        )
    }

    /// LeetCode 79 — Word Search: DFS from every cell, marking the path in place and restoring it.
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        todo!(
            "collect word into Vec<char>; dfs(r, c, k) marks board[r][c] = '#', tries 4 neighbours (checked_add_signed), then restores the letter"
        )
    }

    /// LeetCode 51 — N-Queens: one queen per row; columns and both diagonals as `bool` arrays.
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
        todo!(
            "place row by row; a square (r, c) is attacked if cols[c], diag[r + n - 1 - c] or anti[r + c] is taken"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        for item in &mut v {
            item.sort_unstable();
        }
        v.sort();
        v
    }

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn subsets_cases() {
        assert_eq!(
            sorted(Solution::subsets(vec![1, 2, 3])),
            vec![
                vec![],
                vec![1],
                vec![1, 2],
                vec![1, 2, 3],
                vec![1, 3],
                vec![2],
                vec![2, 3],
                vec![3]
            ]
        );
        assert_eq!(sorted(Solution::subsets(vec![0])), vec![vec![], vec![0]]);
        assert_eq!(Solution::subsets(vec![1, 2, 3, 4, 5]).len(), 32);
    }

    #[test]
    fn permute_cases() {
        assert_eq!(
            sorted_keep_order(Solution::permute(vec![1, 2, 3])),
            vec![
                vec![1, 2, 3],
                vec![1, 3, 2],
                vec![2, 1, 3],
                vec![2, 3, 1],
                vec![3, 1, 2],
                vec![3, 2, 1]
            ]
        );
        assert_eq!(Solution::permute(vec![0, 1]), vec![vec![0, 1], vec![1, 0]]);
        assert_eq!(Solution::permute(vec![7]), vec![vec![7]]);
        assert_eq!(Solution::permute(vec![1, 2, 3, 4, 5]).len(), 120);
    }

    fn sorted_keep_order(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        v.sort(); // a permutation's own order matters, so only the outer list is sorted
        v
    }

    #[test]
    fn combination_sum_cases() {
        assert_eq!(
            sorted(Solution::combination_sum(vec![2, 3, 6, 7], 7)),
            vec![vec![2, 2, 3], vec![7]]
        );
        assert_eq!(
            sorted(Solution::combination_sum(vec![2, 3, 5], 8)),
            vec![vec![2, 2, 2, 2], vec![2, 3, 3], vec![3, 5]]
        );
        assert!(Solution::combination_sum(vec![2], 1).is_empty());
        assert_eq!(Solution::combination_sum(vec![7, 3, 2], 7).len(), 2); // unsorted input
    }

    #[test]
    fn exist_cases() {
        let board = grid(&["ABCE", "SFCS", "ADEE"]);
        assert!(Solution::exist(board.clone(), "ABCCED".to_string()));
        assert!(Solution::exist(board.clone(), "SEE".to_string()));
        assert!(!Solution::exist(board, "ABCB".to_string())); // may not reuse the B
        assert!(Solution::exist(grid(&["A"]), "A".to_string()));
        assert!(!Solution::exist(grid(&["AB"]), "ABA".to_string()));
    }

    #[test]
    fn solve_n_queens_cases() {
        assert_eq!(
            Solution::solve_n_queens(4),
            vec![
                vec![".Q..", "...Q", "Q...", "..Q."],
                vec!["..Q.", "Q...", "...Q", ".Q.."]
            ]
        );
        assert_eq!(Solution::solve_n_queens(1), vec![vec!["Q"]]);
        let counts: Vec<usize> = (1..=8).map(|n| Solution::solve_n_queens(n).len()).collect();
        assert_eq!(counts, vec![1, 0, 0, 2, 10, 4, 40, 92]);
    }
}
