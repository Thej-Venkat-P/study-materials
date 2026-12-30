package d02

import (
	"slices"
	"testing"
)

func equal2D(a, b [][]int) bool {
	return slices.EqualFunc(a, b, slices.Equal[[]int])
}

func TestMoveZeroes(t *testing.T) {
	tests := []struct{ nums, want []int }{
		{[]int{0, 1, 0, 3, 12}, []int{1, 3, 12, 0, 0}},
		{[]int{4, 5}, []int{4, 5}},
		{[]int{0, 0, 1}, []int{1, 0, 0}},
		{[]int{}, []int{}},
	}
	for _, tc := range tests {
		got := slices.Clone(tc.nums)
		moveZeroes(got)
		if !slices.Equal(got, tc.want) {
			t.Errorf("moveZeroes(%v) left %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestSortedSquares(t *testing.T) {
	tests := []struct{ nums, want []int }{
		{[]int{-4, -1, 0, 3, 10}, []int{0, 1, 9, 16, 100}},
		{[]int{-7, -3, -1}, []int{1, 9, 49}},
		{[]int{2, 3}, []int{4, 9}},
		{[]int{-5}, []int{25}},
	}
	for _, tc := range tests {
		if got := sortedSquares(slices.Clone(tc.nums)); !slices.Equal(got, tc.want) {
			t.Errorf("sortedSquares(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}

func TestMerge(t *testing.T) {
	tests := []struct {
		name string
		in   [][]int
		want [][]int
	}{
		{"overlap", [][]int{{1, 3}, {2, 6}, {8, 10}, {15, 18}}, [][]int{{1, 6}, {8, 10}, {15, 18}}},
		{"touch", [][]int{{1, 4}, {4, 5}}, [][]int{{1, 5}}},
		{"not sorted", [][]int{{8, 9}, {1, 2}}, [][]int{{1, 2}, {8, 9}}},
		{"one inside the other", [][]int{{1, 10}, {2, 3}, {4, 5}}, [][]int{{1, 10}}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if got := merge(tc.in); !equal2D(got, tc.want) {
				t.Errorf("got %v, want %v", got, tc.want)
			}
		})
	}
}

func TestMinSubArrayLen(t *testing.T) {
	tests := []struct {
		target int
		nums   []int
		want   int
	}{
		{7, []int{2, 3, 1, 2, 4, 3}, 2},
		{4, []int{1, 4, 4}, 1},
		{11, []int{1, 1, 1, 1}, 0},
		{4, []int{1, 1, 1, 1}, 4},
	}
	for _, tc := range tests {
		if got := minSubArrayLen(tc.target, tc.nums); got != tc.want {
			t.Errorf("minSubArrayLen(%d, %v) = %d, want %d", tc.target, tc.nums, got, tc.want)
		}
	}
}

func TestRotate(t *testing.T) {
	tests := []struct{ matrix, want [][]int }{
		{[][]int{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}, [][]int{{7, 4, 1}, {8, 5, 2}, {9, 6, 3}}},
		{[][]int{{1, 2}, {3, 4}}, [][]int{{3, 1}, {4, 2}}},
		{[][]int{{1}}, [][]int{{1}}},
	}
	for _, tc := range tests {
		got := make([][]int, len(tc.matrix))
		for r, row := range tc.matrix {
			got[r] = slices.Clone(row)
		}
		rotate(got)
		if !equal2D(got, tc.want) {
			t.Errorf("rotate(%v) left %v, want %v", tc.matrix, got, tc.want)
		}
	}
}

func TestThreeSum(t *testing.T) {
	tests := []struct {
		nums []int
		want [][]int
	}{
		{[]int{-1, 0, 1, 2, -1, -4}, [][]int{{-1, -1, 2}, {-1, 0, 1}}},
		{[]int{0, 0, 0, 0}, [][]int{{0, 0, 0}}},
		{[]int{-2, 0, 0, 2, 2}, [][]int{{-2, 0, 2}}},
		{[]int{0, 1, 1}, nil},
	}
	for _, tc := range tests {
		got := threeSum(slices.Clone(tc.nums))
		for _, triple := range got {
			slices.Sort(triple) // LeetCode accepts any order, so the test does too
		}
		slices.SortFunc(got, slices.Compare[[]int])
		if !equal2D(got, tc.want) {
			t.Errorf("threeSum(%v) = %v, want %v", tc.nums, got, tc.want)
		}
	}
}
