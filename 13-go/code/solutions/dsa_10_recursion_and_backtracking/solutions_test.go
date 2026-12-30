package dsa10

import (
	"math/rand/v2"
	"slices"
	"testing"
)

// sorted puts the outer slice in order, so that the order of the search doesn't matter.
func sorted(v [][]int) [][]int {
	slices.SortFunc(v, slices.Compare[[]int])
	return v
}

func equal(a, b [][]int) bool { return slices.EqualFunc(a, b, slices.Equal[[]int]) }

func TestSubsets(t *testing.T) {
	tests := []struct {
		nums []int
		want [][]int
	}{
		{[]int{1, 2, 3}, [][]int{{}, {1}, {1, 2}, {1, 2, 3}, {1, 3}, {2}, {2, 3}, {3}}},
		{[]int{0}, [][]int{{}, {0}}},
		{nil, [][]int{{}}},
	}
	for _, tc := range tests {
		if got := sorted(subsets(tc.nums)); !equal(got, tc.want) {
			t.Errorf("subsets(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

// Every bit mask is one subset: the simple way must agree with backtracking.
func TestSubsetsRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 200 {
		nums := rng.Perm(20)[:rng.IntN(9)]
		var want [][]int
		for mask := range 1 << len(nums) {
			var subset []int
			for i, x := range nums {
				if mask&(1<<i) != 0 {
					subset = append(subset, x)
				}
			}
			want = append(want, subset)
		}
		if got := sorted(subsets(nums)); !equal(got, sorted(want)) {
			t.Fatalf("subsets(%v) = %v, want %v", nums, got, want)
		}
	}
}

func TestPermute(t *testing.T) {
	tests := []struct {
		nums []int
		want [][]int
	}{
		{[]int{1, 2, 3}, [][]int{{1, 2, 3}, {1, 3, 2}, {2, 1, 3}, {2, 3, 1}, {3, 1, 2}, {3, 2, 1}}},
		{[]int{0, 1}, [][]int{{0, 1}, {1, 0}}},
		{[]int{7}, [][]int{{7}}},
	}
	for _, tc := range tests {
		if got := sorted(permute(tc.nums)); !equal(got, tc.want) {
			t.Errorf("permute(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
	if got := len(permute([]int{1, 2, 3, 4, 5})); got != 120 {
		t.Errorf("permute of 5 numbers gave %d results, want 120", got)
	}
}

func TestCombinationSum(t *testing.T) {
	tests := []struct {
		candidates []int
		target     int
		want       [][]int
	}{
		{[]int{2, 3, 6, 7}, 7, [][]int{{2, 2, 3}, {7}}},
		{[]int{2, 3, 5}, 8, [][]int{{2, 2, 2, 2}, {2, 3, 3}, {3, 5}}},
		{[]int{2}, 1, nil},
		{[]int{7, 3, 2}, 7, [][]int{{2, 2, 3}, {7}}},
	}
	for _, tc := range tests {
		if got := sorted(combinationSum(tc.candidates, tc.target)); !equal(got, tc.want) {
			t.Errorf("combinationSum(%v, %d) = %v, want %v", tc.candidates, tc.target, got, tc.want)
		}
	}
}

func TestExist(t *testing.T) {
	tests := []struct {
		rows []string
		word string
		want bool
	}{
		{[]string{"ABCE", "SFCS", "ADEE"}, "ABCCED", true},
		{[]string{"ABCE", "SFCS", "ADEE"}, "SEE", true},
		{[]string{"ABCE", "SFCS", "ADEE"}, "ABCB", false}, // the B can't be used twice
		{[]string{"A"}, "A", true},
		{[]string{"AB"}, "ABA", false},
		{[]string{"AA"}, "B", false},
	}
	for _, tc := range tests {
		var board [][]byte
		for _, row := range tc.rows {
			board = append(board, []byte(row))
		}
		if got := exist(board, tc.word); got != tc.want {
			t.Errorf("exist(%q, %q) = %v, want %v", tc.rows, tc.word, got, tc.want)
		}
		for i, row := range tc.rows {
			if string(board[i]) != row {
				t.Errorf("exist(%q, %q) left the board changed: %q", tc.rows, tc.word, board)
			}
		}
	}
}

func TestSolveNQueens(t *testing.T) {
	want := [][]string{{".Q..", "...Q", "Q...", "..Q."}, {"..Q.", "Q...", "...Q", ".Q.."}}
	if got := solveNQueens(4); !slices.EqualFunc(got, want, slices.Equal[[]string]) {
		t.Errorf("solveNQueens(4) = %q, want %q", got, want)
	}
	for n, count := range []int{1: 1, 2: 0, 3: 0, 4: 2, 5: 10, 6: 4, 7: 40, 8: 92} {
		if n == 0 {
			continue
		}
		if got := len(solveNQueens(n)); got != count {
			t.Errorf("solveNQueens(%d) gave %d boards, want %d", n, got, count)
		}
	}
}
