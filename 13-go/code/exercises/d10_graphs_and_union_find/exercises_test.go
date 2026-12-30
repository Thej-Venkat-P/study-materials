package d10

import (
	"fmt"
	"slices"
	"testing"
)

func TestNumIslands(t *testing.T) {
	tests := []struct {
		grid []string
		want int
	}{
		{[]string{"11000", "11000", "00100", "00011"}, 3},
		{[]string{"111", "101", "111"}, 1},
		{[]string{"101", "010", "101"}, 5},
		{[]string{"0"}, 0},
	}
	for _, tc := range tests {
		var grid [][]byte
		for _, row := range tc.grid {
			grid = append(grid, []byte(row))
		}
		if got := numIslands(grid); got != tc.want {
			t.Errorf("numIslands(%q) = %d, want %d", tc.grid, got, tc.want)
		}
	}
}

func TestUpdateMatrix(t *testing.T) {
	tests := []struct {
		in   [][]int
		want string
	}{
		{[][]int{{0, 0, 0}, {0, 1, 0}, {1, 1, 1}}, "[[0 0 0] [0 1 0] [1 2 1]]"},
		{[][]int{{1, 1, 1, 0, 1}}, "[[3 2 1 0 1]]"},
		{[][]int{{1, 1}, {1, 1}, {1, 0}}, "[[3 2] [2 1] [1 0]]"},
	}
	for _, tc := range tests {
		in := fmt.Sprint(tc.in)
		if got := fmt.Sprint(updateMatrix(tc.in)); got != tc.want {
			t.Errorf("updateMatrix(%s) = %s, want %s", in, got, tc.want)
		}
	}
}

func TestCanFinish(t *testing.T) {
	tests := []struct {
		name  string
		n     int
		pairs [][]int
		want  bool
	}{
		{"one after the other", 3, [][]int{{1, 0}, {2, 1}}, true},
		{"cycle of two", 2, [][]int{{1, 0}, {0, 1}}, false},
		{"two courses need the same one", 4, [][]int{{1, 0}, {2, 0}, {3, 1}, {3, 2}}, true},
		{"cycle at the end of a chain", 4, [][]int{{0, 1}, {1, 2}, {2, 3}, {3, 1}}, false},
		{"no pairs", 2, nil, true},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if got := canFinish(tc.n, tc.pairs); got != tc.want {
				t.Errorf("canFinish(%d, %v) = %t, want %t", tc.n, tc.pairs, got, tc.want)
			}
		})
	}
}

func TestNetworkDelayTime(t *testing.T) {
	tests := []struct {
		times      [][]int
		n, k, want int
	}{
		{[][]int{{1, 2, 4}, {1, 3, 1}, {3, 2, 2}, {2, 4, 1}}, 4, 1, 4},
		{[][]int{{1, 2, 1}}, 2, 2, -1},
		{[][]int{{1, 2, 1}, {2, 3, 2}, {1, 3, 9}}, 3, 1, 3},
		{nil, 1, 1, 0},
	}
	for _, tc := range tests {
		if got := networkDelayTime(tc.times, tc.n, tc.k); got != tc.want {
			t.Errorf("networkDelayTime(%v, %d, %d) = %d, want %d", tc.times, tc.n, tc.k, got, tc.want)
		}
	}
}

func TestFindRedundantConnection(t *testing.T) {
	tests := []struct {
		edges [][]int
		want  []int
	}{
		{[][]int{{1, 2}, {1, 3}, {2, 3}}, []int{2, 3}},
		{[][]int{{1, 2}, {2, 3}, {3, 4}, {1, 4}, {1, 5}}, []int{1, 4}},
		{[][]int{{3, 4}, {1, 2}, {2, 4}, {3, 5}, {2, 5}}, []int{2, 5}},
	}
	for _, tc := range tests {
		if got := findRedundantConnection(tc.edges); !slices.Equal(got, tc.want) {
			t.Errorf("findRedundantConnection(%v) = %v, want %v", tc.edges, got, tc.want)
		}
	}
}

func TestLadderLength(t *testing.T) {
	tests := []struct {
		begin, end string
		words      []string
		want       int
	}{
		{"cold", "warm", []string{"cord", "card", "ward", "warm", "corm", "worm"}, 5},
		{"cat", "dog", []string{"cot", "cog", "cat"}, 0},
		{"a", "c", []string{"a", "b", "c"}, 2},
		{"lead", "gold", []string{"load", "goad", "gold", "lend"}, 4},
	}
	for _, tc := range tests {
		if got := ladderLength(tc.begin, tc.end, tc.words); got != tc.want {
			t.Errorf("ladderLength(%q, %q, %q) = %d, want %d", tc.begin, tc.end, tc.words, got, tc.want)
		}
	}
}
