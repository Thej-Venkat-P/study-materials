package dsa05

import (
	"math"
	"math/rand/v2"
	"slices"
	"testing"
)

func TestFindMaxAverage(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want float64
	}{
		{[]int{1, 12, -5, -6, 50, 3}, 4, 12.75},
		{[]int{5}, 1, 5},
		{[]int{-1, -2, -3}, 2, -1.5},
	}
	for _, tc := range tests {
		if got := findMaxAverage(tc.nums, tc.k); math.Abs(got-tc.want) > 1e-9 {
			t.Errorf("findMaxAverage(%v, %d) = %v, want %v", tc.nums, tc.k, got, tc.want)
		}
	}
}

func TestLengthOfLongestSubstring(t *testing.T) {
	tests := []struct {
		s    string
		want int
	}{
		{"abcabcbb", 3}, {"bbbbb", 1}, {"pwwkew", 3}, {"", 0}, {" ", 1}, {"dvdf", 3}, {"abba", 2},
	}
	for _, tc := range tests {
		if got := lengthOfLongestSubstring(tc.s); got != tc.want {
			t.Errorf("lengthOfLongestSubstring(%q) = %d, want %d", tc.s, got, tc.want)
		}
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
		{11, []int{1, 1, 1, 1, 1, 1, 1, 1}, 0},
		{6, []int{1, 2, 3}, 3},
		{1, nil, 0},
	}
	for _, tc := range tests {
		if got := minSubArrayLen(tc.target, tc.nums); got != tc.want {
			t.Errorf("minSubArrayLen(%d, %v) = %d, want %d", tc.target, tc.nums, got, tc.want)
		}
	}
}

func TestFindAnagrams(t *testing.T) {
	tests := []struct {
		s, p string
		want []int
	}{
		{"cbaebabacd", "abc", []int{0, 6}},
		{"abab", "ab", []int{0, 1, 2}},
		{"a", "ab", nil},
		{"ab", "ab", []int{0}},
	}
	for _, tc := range tests {
		if got := findAnagrams(tc.s, tc.p); !slices.Equal(got, tc.want) {
			t.Errorf("findAnagrams(%q, %q) = %v, want %v", tc.s, tc.p, got, tc.want)
		}
	}
}

func TestMaxSlidingWindow(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want []int
	}{
		{[]int{1, 3, -1, -3, 5, 3, 6, 7}, 3, []int{3, 3, 5, 5, 6, 7}},
		{[]int{1}, 1, []int{1}},
		{[]int{9, 8, 7, 6}, 2, []int{9, 8, 7}},
		{[]int{2, 2, 2}, 2, []int{2, 2}},
	}
	for _, tc := range tests {
		if got := maxSlidingWindow(tc.nums, tc.k); !slices.Equal(got, tc.want) {
			t.Errorf("maxSlidingWindow(%v, %d) = %v, want %v", tc.nums, tc.k, got, tc.want)
		}
	}
}

// The simple O(n·k) version must agree with the deque on random input.
func TestMaxSlidingWindowRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, 1+rng.IntN(12))
		for i := range nums {
			nums[i] = rng.IntN(9) - 4
		}
		k := 1 + rng.IntN(len(nums))
		var want []int
		for i := range len(nums) - k + 1 {
			want = append(want, slices.Max(nums[i:i+k]))
		}
		if got := maxSlidingWindow(nums, k); !slices.Equal(got, want) {
			t.Fatalf("maxSlidingWindow(%v, %d) = %v, want %v", nums, k, got, want)
		}
	}
}
