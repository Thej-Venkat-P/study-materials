//! DSA lesson 10 — Recursion and backtracking (reference solutions).
//!
//! The lesson is `08-dsa/10_recursion_and_backtracking.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_10` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 78 — Subsets: every node of the decision tree is a subset.
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(nums: &[i32], start: usize, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {
            res.push(path.clone()); // record a copy: `path` keeps changing
            for (i, &x) in nums.iter().enumerate().skip(start) {
                path.push(x); // choose
                backtrack(nums, i + 1, path, res); // explore: only later items
                path.pop(); // unchoose
            }
        }
        let mut res = Vec::new();
        backtrack(&nums, 0, &mut Vec::new(), &mut res);
        res
    }

    /// LeetCode 46 — Permutations: any unused item may come next.
    pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn backtrack(
            nums: &[i32],
            used: &mut [bool],
            path: &mut Vec<i32>,
            res: &mut Vec<Vec<i32>>,
        ) {
            if path.len() == nums.len() {
                res.push(path.clone());
                return;
            }
            for (i, &x) in nums.iter().enumerate() {
                if used[i] {
                    continue;
                }
                used[i] = true; // choose
                path.push(x);
                backtrack(nums, used, path, res); // explore
                path.pop(); // unchoose
                used[i] = false;
            }
        }
        let mut res = Vec::new();
        backtrack(
            &nums,
            &mut vec![false; nums.len()],
            &mut Vec::new(),
            &mut res,
        );
        res
    }

    /// LeetCode 39 — Combination Sum: sorted candidates, reuse allowed, prune with `break`.
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        fn backtrack(
            cands: &[i32],
            start: usize,
            remaining: i32,
            path: &mut Vec<i32>,
            res: &mut Vec<Vec<i32>>,
        ) {
            if remaining == 0 {
                res.push(path.clone());
                return;
            }
            for (i, &c) in cands.iter().enumerate().skip(start) {
                if c > remaining {
                    break; // sorted: every later candidate is too big as well
                }
                path.push(c);
                backtrack(cands, i, remaining - c, path, res); // `i`, not `i + 1`: c may be reused
                path.pop();
            }
        }
        let mut cands = candidates;
        cands.sort_unstable();
        let mut res = Vec::new();
        backtrack(&cands, 0, target, &mut Vec::new(), &mut res);
        res
    }

    /// LeetCode 79 — Word Search: DFS from every cell, marking the path in place and restoring it.
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        fn dfs(board: &mut [Vec<char>], word: &[char], r: usize, c: usize) -> bool {
            if board[r][c] != word[0] {
                return false;
            }
            if word.len() == 1 {
                return true;
            }
            board[r][c] = '#'; // choose: mark the cell as used by the current path
            let mut found = false;
            for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                // checked_add_signed returns None instead of wrapping below 0
                if let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc))
                    && nr < board.len()
                    && nc < board[0].len()
                    && dfs(board, &word[1..], nr, nc)
                {
                    found = true;
                    break;
                }
            }
            board[r][c] = word[0]; // unchoose: the cell held word[0], so restore it
            found
        }
        let word: Vec<char> = word.chars().collect();
        let mut board = board;
        for r in 0..board.len() {
            for c in 0..board[0].len() {
                if dfs(&mut board, &word, r, c) {
                    return true;
                }
            }
        }
        false
    }

    /// LeetCode 51 — N-Queens: one queen per row; columns and both diagonals as `bool` arrays.
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
        struct Board {
            n: usize,
            cols: Vec<bool>,
            diag: Vec<bool>, // r + (n - 1) - c is constant along a "\" diagonal (never negative)
            anti: Vec<bool>, // r + c is constant along a "/" diagonal
            queens: Vec<usize>, // queens[r] = column of the queen in row r
            res: Vec<Vec<String>>,
        }
        impl Board {
            fn place(&mut self, r: usize) {
                if r == self.n {
                    let rows = self.queens.iter().map(|&c| {
                        (0..self.n)
                            .map(|j| if j == c { 'Q' } else { '.' })
                            .collect()
                    });
                    self.res.push(rows.collect());
                    return;
                }
                for c in 0..self.n {
                    let (d, a) = (r + self.n - 1 - c, r + c);
                    if self.cols[c] || self.diag[d] || self.anti[a] {
                        continue; // prune: attacked square
                    }
                    (self.cols[c], self.diag[d], self.anti[a]) = (true, true, true);
                    self.queens.push(c);
                    self.place(r + 1);
                    self.queens.pop();
                    (self.cols[c], self.diag[d], self.anti[a]) = (false, false, false);
                }
            }
        }
        let n = n as usize;
        let mut board = Board {
            n,
            cols: vec![false; n],
            diag: vec![false; 2 * n],
            anti: vec![false; 2 * n],
            queens: Vec::with_capacity(n),
            res: Vec::new(),
        };
        board.place(0);
        board.res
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
