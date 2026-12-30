package dsa03

import (
	"math/rand/v2"
	"slices"
	"testing"
)

func TestTwoSum(t *testing.T) {
	tests := []struct {
		nums   []int
		target int
		want   []int
	}{
		{[]int{2, 7, 11, 15}, 9, []int{0, 1}}, {[]int{3, 2, 4}, 6, []int{1, 2}},
		{[]int{3, 3}, 6, []int{0, 1}}, {[]int{-3, 4, 3, 90}, 0, []int{0, 2}},
		{[]int{1}, 2, nil}, {nil, 0, nil},
	}
	for _, tc := range tests {
		if got := twoSum(tc.nums, tc.target); !slices.Equal(got, tc.want) {
			t.Errorf("twoSum(%v, %d) = %v, want %v", tc.nums, tc.target, got, tc.want)
		}
	}
}

func TestIsAnagram(t *testing.T) {
	tests := []struct {
		s, t string
		want bool
	}{
		{"anagram", "nagaram", true}, {"rat", "car", false}, {"a", "ab", false},
		{"", "", true}, {"aab", "abb", false},
	}
	for _, tc := range tests {
		if got := isAnagram(tc.s, tc.t); got != tc.want {
			t.Errorf("isAnagram(%q, %q) = %v, want %v", tc.s, tc.t, got, tc.want)
		}
	}
}

// Groups and their members may come in any order: sort both before comparing.
func normalise(groups [][]string) [][]string {
	for _, g := range groups {
		slices.Sort(g)
	}
	slices.SortFunc(groups, slices.Compare[[]string])
	return groups
}

func TestGroupAnagrams(t *testing.T) {
	tests := []struct {
		strs []string
		want [][]string
	}{
		{[]string{"eat", "tea", "tan", "ate", "nat", "bat"}, [][]string{{"ate", "eat", "tea"}, {"bat"}, {"nat", "tan"}}},
		{[]string{""}, [][]string{{""}}},
		{[]string{"a"}, [][]string{{"a"}}},
		{nil, nil},
	}
	for _, tc := range tests {
		got := normalise(groupAnagrams(tc.strs))
		if !slices.EqualFunc(got, tc.want, slices.Equal[[]string]) {
			t.Errorf("groupAnagrams(%q) = %q, want %q", tc.strs, got, tc.want)
		}
	}
}

func TestTopKFrequent(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want []int // sorted
	}{
		{[]int{1, 1, 1, 2, 2, 3}, 2, []int{1, 2}}, {[]int{1}, 1, []int{1}},
		{[]int{4, 4, -1, -1, -1, 7}, 2, []int{-1, 4}}, {[]int{5, 6, 5, 6, 7}, 2, []int{5, 6}},
	}
	for _, tc := range tests {
		got := topKFrequent(tc.nums, tc.k)
		slices.Sort(got)
		if !slices.Equal(got, tc.want) {
			t.Errorf("topKFrequent(%v, %d) = %v, want %v", tc.nums, tc.k, got, tc.want)
		}
	}
}

func TestLongestConsecutive(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{100, 4, 200, 1, 3, 2}, 4}, {[]int{0, 3, 7, 2, 5, 8, 4, 6, 0, 1}, 9},
		{nil, 0}, {[]int{1, 0, 1, 2}, 3}, {[]int{9, 1, 4, 7, 3, -1, 0, 5, 8, -1, 6}, 7},
		{[]int{2, 2, 2}, 1},
	}
	for _, tc := range tests {
		if got := longestConsecutive(tc.nums); got != tc.want {
			t.Errorf("longestConsecutive(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

// Sorting and counting neighbours must agree with the set.
func TestLongestConsecutiveRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		nums := make([]int, rng.IntN(12))
		for i := range nums {
			nums[i] = rng.IntN(15) - 7
		}
		sorted := slices.Clone(nums)
		slices.Sort(sorted)
		sorted = slices.Compact(sorted)
		want, run := 0, 0
		for i, x := range sorted {
			if i > 0 && x == sorted[i-1]+1 {
				run++
			} else {
				run = 1
			}
			want = max(want, run)
		}
		if got := longestConsecutive(nums); got != want {
			t.Fatalf("longestConsecutive(%v) = %d, want %d", nums, got, want)
		}
	}
}
