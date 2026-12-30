package d05

import (
	"slices"
	"testing"
)

func TestIntersection(t *testing.T) {
	tests := []struct{ a, b, want []int }{
		{[]int{1, 2, 2, 1}, []int{2, 2}, []int{2}},
		{[]int{4, 9, 5}, []int{9, 4, 9, 8, 4}, []int{4, 9}},
		{[]int{1}, []int{2}, nil},
	}
	for _, tc := range tests {
		got := intersection(tc.a, tc.b)
		slices.Sort(got)
		if !slices.Equal(got, tc.want) {
			t.Errorf("intersection(%v, %v) = %v, want %v", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestIsIsomorphic(t *testing.T) {
	tests := []struct {
		s, t string
		want bool
	}{
		{"egg", "add", true},
		{"paper", "title", true},
		{"foo", "bar", false},
		{"badc", "baba", false}, // two letters may not become the same one
	}
	for _, tc := range tests {
		if got := isIsomorphic(tc.s, tc.t); got != tc.want {
			t.Errorf("isIsomorphic(%q, %q) = %t, want %t", tc.s, tc.t, got, tc.want)
		}
	}
}

func TestLongestConsecutive(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{100, 4, 200, 1, 3, 2}, 4},
		{[]int{0, 3, 7, 2, 5, 8, 4, 6, 0, 1}, 9},
		{[]int{1, 0, 1, 2}, 3},
		{nil, 0},
	}
	for _, tc := range tests {
		if got := longestConsecutive(tc.nums); got != tc.want {
			t.Errorf("longestConsecutive(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestSubarraysDivByK(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want int
	}{
		{[]int{4, 5, 0, -2, -3, 1}, 5, 7},
		{[]int{5}, 9, 0},
		{[]int{-1, 2, 9}, 2, 2},
		{[]int{0, 0}, 3, 3},
	}
	for _, tc := range tests {
		if got := subarraysDivByK(tc.nums, tc.k); got != tc.want {
			t.Errorf("subarraysDivByK(%v, %d) = %d, want %d", tc.nums, tc.k, got, tc.want)
		}
	}
}

func board(rows ...string) [][]byte {
	out := make([][]byte, len(rows))
	for r, row := range rows {
		out[r] = []byte(row)
	}
	return out
}

func TestIsValidSudoku(t *testing.T) {
	valid := []string{
		"53..7....",
		"6..195...",
		".98....6.",
		"8...6...3",
		"4..8.3..1",
		"7...2...6",
		".6....28.",
		"...419..5",
		"....8..79",
	}
	tests := []struct {
		name string
		row  int // this row is replaced
		with string
		want bool
	}{
		{"valid", 0, valid[0], true},
		{"twice in a row", 0, "53..7...5", false},
		{"twice in a column", 0, "83..7....", false},
		{"twice in a box", 2, ".95....6.", false},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			rows := slices.Clone(valid)
			rows[tc.row] = tc.with
			if got := isValidSudoku(board(rows...)); got != tc.want {
				t.Errorf("row %d = %q: got %t, want %t", tc.row, tc.with, got, tc.want)
			}
		})
	}
}

func TestRandomizedSet(t *testing.T) {
	s := Constructor()
	check := func(call string, got, want bool) {
		t.Helper()
		if got != want {
			t.Errorf("%s = %t, want %t", call, got, want)
		}
	}
	check("Insert(1)", s.Insert(1), true)
	check("Insert(1) again", s.Insert(1), false)
	check("Remove(2)", s.Remove(2), false)
	check("Insert(2)", s.Insert(2), true)
	check("Insert(3)", s.Insert(3), true)
	check("Remove(1)", s.Remove(1), true)
	check("Remove(3), the last one", s.Remove(3), true)
	check("Insert(4)", s.Insert(4), true)
	if t.Failed() {
		return
	}
	count := map[int]int{}
	for range 1000 {
		count[s.GetRandom()]++
	}
	// 2 and 4 are left. Fewer than 350 of 1,000 is practically impossible for a fair choice.
	if len(count) != 2 || count[2] < 350 || count[4] < 350 {
		t.Errorf("1,000 random values from {2, 4}: got the counts %v", count)
	}
}
