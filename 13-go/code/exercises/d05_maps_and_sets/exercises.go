// Package d05 holds the exercises for "Maps and sets".
// The functions have the names and types of the LeetCode problems, so you can paste them there.
//
//	go test ./exercises/d05...
package d05

// LeetCode 349: the values that occur in both slices, each one once, in any order.
func intersection(nums1 []int, nums2 []int) []int {
	return nil // TODO: exercise 1
}

// LeetCode 205: can you turn s into t by replacing each character with another one?
// Equal characters get the same replacement, different characters different ones.
func isIsomorphic(s string, t string) bool {
	return false // TODO: exercise 2
}

// LeetCode 128: the length of the longest run of numbers like 4, 5, 6, 7 in nums, in O(n).
func longestConsecutive(nums []int) int {
	return 0 // TODO: exercise 3
}

// LeetCode 974: how many parts of neighbours have a sum that k divides? Numbers may be negative.
func subarraysDivByK(nums []int, k int) int {
	return 0 // TODO: exercise 4
}

// LeetCode 36: no digit twice in a row, a column or a 3 x 3 box. '.' is an empty cell.
func isValidSudoku(board [][]byte) bool {
	return false // TODO: exercise 5
}

// RandomizedSet is LeetCode 380: a set with a random choice, everything in O(1) on average.
type RandomizedSet struct {
	// TODO: exercise 6
}

func Constructor() RandomizedSet {
	return RandomizedSet{}
}

// Insert adds val and reports whether it was new.
func (s *RandomizedSet) Insert(val int) bool {
	return false
}

// Remove deletes val and reports whether it was there.
func (s *RandomizedSet) Remove(val int) bool {
	return false
}

// GetRandom returns one of the values, each with the same probability.
func (s *RandomizedSet) GetRandom() int {
	return 0
}
