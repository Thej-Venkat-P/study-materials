// Package dsa03 holds the Go templates of the DSA lesson "Hashing".
//
// Lesson: 08-dsa/03_hashing.ipynb, section "In Go". Run: go test ./solutions/dsa_03...
package dsa03

import (
	"maps"
	"slices"
)

// LeetCode 1, Two Sum: a map from value to index, one pass.
func twoSum(nums []int, target int) []int {
	indexOf := map[int]int{}
	for i, x := range nums {
		if j, ok := indexOf[target-x]; ok { // ok, because index 0 is a real answer
			return []int{j, i}
		}
		indexOf[x] = i // after the lookup: x must not pair with itself
	}
	return nil
}

// LeetCode 242, Valid Anagram: 26 letter counts, O(n).
func isAnagram(s string, t string) bool {
	if len(s) != len(t) {
		return false
	}
	var count [26]int
	for i := range len(s) {
		count[s[i]-'a']++
		count[t[i]-'a']--
	}
	return count == [26]int{} // all 26 are zero
}

// LeetCode 49, Group Anagrams: an array of 26 counts is a map key.
func groupAnagrams(strs []string) [][]string {
	groups := map[[26]int][]string{}
	for _, s := range strs {
		var key [26]int // an array can be a key, a slice can't
		for i := range len(s) {
			key[s[i]-'a']++
		}
		groups[key] = append(groups[key], s) // a new key starts from a nil slice
	}
	return slices.Collect(maps.Values(groups)) // in random order
}

// LeetCode 347, Top K Frequent Elements: count, then one bucket per count, O(n).
func topKFrequent(nums []int, k int) []int {
	count := map[int]int{}
	for _, x := range nums {
		count[x]++
	}
	buckets := make([][]int, len(nums)+1) // buckets[c]: the values that occur c times
	for x, c := range count {
		buckets[c] = append(buckets[c], x)
	}
	out := make([]int, 0, k)
	for c := len(nums); c > 0 && len(out) < k; c-- {
		out = append(out, buckets[c]...)
	}
	return out[:k]
}

// LeetCode 128, Longest Consecutive Sequence: walk only from the start of a run, O(n).
func longestConsecutive(nums []int) int {
	set := make(map[int]bool, len(nums))
	for _, x := range nums {
		set[x] = true
	}
	best := 0
	for x := range set { // over the set, so equal numbers count once
		if set[x-1] {
			continue // not the start of a run
		}
		end := x
		for set[end+1] {
			end++
		}
		best = max(best, end-x+1)
	}
	return best
}
