// Package d05 holds the solutions for "Maps and sets".
package d05

import "math/rand/v2"

// LeetCode 349, Intersection of Two Arrays.
func intersection(nums1 []int, nums2 []int) []int {
	first := map[int]bool{}
	for _, v := range nums1 {
		first[v] = true
	}
	var out []int
	for _, v := range nums2 {
		if first[v] {
			out = append(out, v)
			delete(first, v) // report each value once
		}
	}
	return out
}

// LeetCode 205, Isomorphic Strings.
func isIsomorphic(s string, t string) bool {
	if len(s) != len(t) {
		return false
	}
	there, back := map[byte]byte{}, map[byte]byte{}
	for i := range len(s) {
		a, b := s[i], t[i]
		if x, ok := there[a]; ok && x != b {
			return false
		}
		if y, ok := back[b]; ok && y != a {
			return false
		}
		there[a], back[b] = b, a
	}
	return true
}

// LeetCode 128, Longest Consecutive Sequence.
func longestConsecutive(nums []int) int {
	set := make(map[int]bool, len(nums))
	for _, v := range nums {
		set[v] = true
	}
	best := 0
	for v := range set { // over the set, so equal numbers count once
		if set[v-1] {
			continue // not the start of a run
		}
		end := v
		for set[end+1] {
			end++
		}
		best = max(best, end-v+1)
	}
	return best
}

// LeetCode 974, Subarray Sums Divisible by K.
func subarraysDivByK(nums []int, k int) int {
	count := map[int]int{0: 1} // remainder -> how often
	rest, total := 0, 0
	for _, v := range nums {
		rest = ((rest+v)%k + k) % k // never negative
		total += count[rest]
		count[rest]++
	}
	return total
}

// LeetCode 36, Valid Sudoku.
func isValidSudoku(board [][]byte) bool {
	type mark struct {
		kind  byte // 'r' row, 'c' column, 'b' box
		index int
		digit byte
	}
	seen := map[mark]bool{}
	for r, row := range board {
		for c, digit := range row {
			if digit == '.' {
				continue
			}
			for _, m := range []mark{{'r', r, digit}, {'c', c, digit}, {'b', r/3*3 + c/3, digit}} {
				if seen[m] {
					return false
				}
				seen[m] = true
			}
		}
	}
	return true
}

// RandomizedSet is LeetCode 380, Insert Delete GetRandom O(1).
type RandomizedSet struct {
	values []int       // for the random choice
	index  map[int]int // value -> its place in values
}

func Constructor() RandomizedSet {
	return RandomizedSet{index: map[int]int{}}
}

func (s *RandomizedSet) Insert(val int) bool {
	if _, ok := s.index[val]; ok {
		return false
	}
	s.index[val] = len(s.values)
	s.values = append(s.values, val)
	return true
}

func (s *RandomizedSet) Remove(val int) bool {
	i, ok := s.index[val]
	if !ok {
		return false
	}
	last := s.values[len(s.values)-1]
	s.values[i] = last // the last value fills the gap
	s.index[last] = i
	s.values = s.values[:len(s.values)-1]
	delete(s.index, val)
	return true
}

func (s *RandomizedSet) GetRandom() int {
	return s.values[rand.IntN(len(s.values))]
}
