// Package b04 holds the reference solutions for "Arrays, slices and maps".
package b04

import (
	"cmp"
	"maps"
	"slices"
	"strings"
)

// Without returns a new slice with all values of s except s[i]. It doesn't change s.
func Without(s []int, i int) []int {
	out := make([]int, 0, len(s)-1)
	out = append(out, s[:i]...)
	return append(out, s[i+1:]...)
}

// WordCount counts the words of text. Upper and lower case count as the same word.
func WordCount(text string) map[string]int {
	counts := map[string]int{}
	for _, w := range strings.Fields(strings.ToLower(text)) {
		counts[w]++
	}
	return counts
}

// Chunk cuts s into pieces of n values; the last piece may be shorter.
// An append to one piece must not change another piece.
func Chunk(s []int, n int) [][]int {
	out := make([][]int, 0, (len(s)+n-1)/n)
	for len(s) > n {
		out = append(out, s[:n:n])
		s = s[n:]
	}
	if len(s) > 0 {
		out = append(out, s[:len(s):len(s)])
	}
	return out
}

// DropZeros removes all zeros from s, in the same array and without a new allocation.
func DropZeros(s []int) []int {
	kept := s[:0]
	for _, v := range s {
		if v != 0 {
			kept = append(kept, v)
		}
	}
	return kept
}

// TopK returns the k words with the highest counts. Equal counts come in alphabetical order.
func TopK(counts map[string]int, k int) []string {
	words := slices.SortedFunc(maps.Keys(counts), func(a, b string) int {
		return cmp.Or(cmp.Compare(counts[b], counts[a]), cmp.Compare(a, b))
	})
	return words[:min(k, len(words))]
}

// Subsets returns all subsets of nums.
func Subsets(nums []int) [][]int {
	var out [][]int
	var path []int
	var walk func(i int)
	walk = func(i int) {
		if i == len(nums) {
			out = append(out, slices.Clone(path)) // path keeps changing: store a copy
			return
		}
		walk(i + 1)
		path = append(path, nums[i])
		walk(i + 1)
		path = path[:len(path)-1]
	}
	walk(0)
	return out
}
