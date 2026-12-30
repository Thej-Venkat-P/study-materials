package d11

import (
	"fmt"
	"slices"
	"testing"
)

func TestCountBits(t *testing.T) {
	if got, want := countBits(9), []int{0, 1, 1, 2, 1, 2, 2, 3, 1, 2}; !slices.Equal(got, want) {
		t.Errorf("countBits(9) = %v, want %v", got, want)
	}
	if got, want := countBits(0), []int{0}; !slices.Equal(got, want) {
		t.Errorf("countBits(0) = %v, want %v", got, want)
	}
}

func TestMatrixBlockSum(t *testing.T) {
	m := [][]int{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}
	tests := []struct {
		m    [][]int
		k    int
		want string
	}{
		{m, 0, "[[1 2 3] [4 5 6] [7 8 9]]"},
		{m, 1, "[[12 21 16] [27 45 33] [24 39 28]]"},
		{m, 5, "[[45 45 45] [45 45 45] [45 45 45]]"},
		{[][]int{{1, 2, 3, 4}}, 1, "[[3 6 9 7]]"},
	}
	for _, tc := range tests {
		if got := fmt.Sprint(matrixBlockSum(tc.m, tc.k)); got != tc.want {
			t.Errorf("matrixBlockSum(%v, %d) = %s, want %s", tc.m, tc.k, got, tc.want)
		}
	}
}

func TestMinDistance(t *testing.T) {
	tests := []struct {
		a, b string
		want int
	}{
		{"horse", "house", 1},
		{"kitten", "sitting", 3},
		{"", "abc", 3},
		{"abc", "", 3},
		{"sunday", "saturday", 3},
	}
	for _, tc := range tests {
		if got := minDistance(tc.a, tc.b); got != tc.want {
			t.Errorf("minDistance(%q, %q) = %d, want %d", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestCountSmaller(t *testing.T) {
	tests := []struct{ in, want []int }{
		{[]int{5, 2, 6, 1}, []int{2, 1, 1, 0}},
		{[]int{-1, -1}, []int{0, 0}},
		{[]int{10_000, -10_000, 0}, []int{2, 0, 0}},
		{[]int{3, 2, 1, 2, 3}, []int{3, 1, 0, 0, 0}},
	}
	for _, tc := range tests {
		if got := countSmaller(tc.in); !slices.Equal(got, tc.want) {
			t.Errorf("countSmaller(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
	// 100,000 numbers: comparing every pair would take several seconds.
	big := make([]int, 100_000)
	for i := range big {
		big[i] = -i % 10_000
	}
	if got := countSmaller(big); len(got) != len(big) {
		t.Errorf("100,000 numbers give %d results", len(got))
	}
}
