// Package dsa10 holds the Go templates of the DSA lesson "Recursion and backtracking".
//
// Lesson: 08-dsa/10_recursion_and_backtracking.ipynb, section "In Go". Run: go test ./solutions/dsa_10...
package dsa10

import (
	"bytes"
	"slices"
)

// LeetCode 78, Subsets: every node of the decision tree is a subset.
func subsets(nums []int) [][]int {
	var out [][]int
	path := make([]int, 0, len(nums))
	var backtrack func(start int) // declared first, so that it can call itself
	backtrack = func(start int) {
		out = append(out, slices.Clone(path)) // a copy: path keeps changing
		for i := start; i < len(nums); i++ {
			path = append(path, nums[i]) // choose
			backtrack(i + 1)             // explore: later numbers only
			path = path[:len(path)-1]    // take it back
		}
	}
	backtrack(0)
	return out
}

// LeetCode 46, Permutations: any number that isn't used yet may come next.
func permute(nums []int) [][]int {
	var out [][]int
	path := make([]int, 0, len(nums))
	used := make([]bool, len(nums))
	var backtrack func()
	backtrack = func() {
		if len(path) == len(nums) {
			out = append(out, slices.Clone(path))
			return
		}
		for i, x := range nums {
			if used[i] {
				continue
			}
			used[i] = true
			path = append(path, x)
			backtrack()
			path = path[:len(path)-1]
			used[i] = false
		}
	}
	backtrack()
	return out
}

// LeetCode 39, Combination Sum: sorted candidates, reuse allowed, stop early.
func combinationSum(candidates []int, target int) [][]int {
	slices.Sort(candidates)
	var out [][]int
	var path []int
	var backtrack func(start, remaining int)
	backtrack = func(start, remaining int) {
		if remaining == 0 {
			out = append(out, slices.Clone(path))
			return
		}
		for i := start; i < len(candidates); i++ {
			c := candidates[i]
			if c > remaining {
				break // sorted: all later ones are too large as well
			}
			path = append(path, c)
			backtrack(i, remaining-c) // i, not i+1: c may be used again
			path = path[:len(path)-1]
		}
	}
	backtrack(0, target)
	return out
}

// LeetCode 79, Word Search: depth first from every cell, marking the path in the board.
func exist(board [][]byte, word string) bool {
	var dfs func(r, c, k int) bool // is word[k:] on a path that starts at (r, c)?
	dfs = func(r, c, k int) bool {
		if r < 0 || r >= len(board) || c < 0 || c >= len(board[r]) || board[r][c] != word[k] {
			return false
		}
		if k == len(word)-1 {
			return true
		}
		board[r][c] = '#' // choose: this cell is in use
		found := dfs(r+1, c, k+1) || dfs(r-1, c, k+1) || dfs(r, c+1, k+1) || dfs(r, c-1, k+1)
		board[r][c] = word[k] // take it back
		return found
	}
	for r := range board {
		for c := range board[r] {
			if dfs(r, c, 0) {
				return true
			}
		}
	}
	return false
}

// LeetCode 51, N-Queens: one queen per row, three slices say what is attacked.
func solveNQueens(n int) [][]string {
	var out [][]string
	var board []string // one finished row per queen
	columns := make([]bool, n)
	falling := make([]bool, 2*n) // r-c+n is constant along a "\" diagonal
	rising := make([]bool, 2*n)  // r+c is constant along a "/" diagonal
	var place func(r int)
	place = func(r int) {
		if r == n {
			out = append(out, slices.Clone(board))
			return
		}
		for c := range n {
			if columns[c] || falling[r-c+n] || rising[r+c] {
				continue // attacked
			}
			row := bytes.Repeat([]byte{'.'}, n)
			row[c] = 'Q'
			board = append(board, string(row))
			columns[c], falling[r-c+n], rising[r+c] = true, true, true
			place(r + 1)
			columns[c], falling[r-c+n], rising[r+c] = false, false, false
			board = board[:len(board)-1]
		}
	}
	place(0)
	return out
}
