// Package d03 holds the exercises for "Binary search and sorted data".
// The functions have the names and types of the LeetCode problems, so you can paste them there.
//
//	go test ./exercises/d03...
package d03

// LeetCode 35: the index of target in the sorted slice, or the index where it belongs.
func searchInsert(nums []int, target int) int {
	return 0 // TODO: exercise 1
}

// LeetCode 69: the square root of x, rounded down, without math.Sqrt.
func mySqrt(x int) int {
	return 0 // TODO: exercise 2
}

// LeetCode 34: the first and the last index of target, or [-1 -1].
func searchRange(nums []int, target int) []int {
	return nil // TODO: exercise 3
}

// LeetCode 1011: the smallest capacity that ships all packages, in the given order, within days.
func shipWithinDays(weights []int, days int) int {
	return 0 // TODO: exercise 4
}

// TimeMap is LeetCode 981: it remembers all values of a key with their time.
type TimeMap struct {
	// TODO: exercise 5
}

func Constructor() TimeMap {
	return TimeMap{}
}

// Set stores a value. For each key, the timestamps only grow.
func (m *TimeMap) Set(key string, value string, timestamp int) {
}

// Get returns the value with the largest time that isn't later than timestamp, or "".
func (m *TimeMap) Get(key string, timestamp int) string {
	return ""
}

// LeetCode 33: nums was sorted, then a part of the front was moved to the end.
// Return the index of target, or -1, in O(log n). All values are different.
func search(nums []int, target int) int {
	return 0 // TODO: exercise 6
}
