// Package dsa06 holds the Go templates of the DSA lesson "Binary search".
//
// Lesson: 08-dsa/06_binary_search.ipynb, section "In Go". Run: go test ./solutions/dsa_06...
package dsa06

import (
	"slices"
	"sort"
)

// isBadVersion is the function that LeetCode provides for problem 278. A test sets it.
var isBadVersion func(version int) bool

// LeetCode 278, First Bad Version: the first version from 1 to n for which the answer is yes.
func firstBadVersion(n int) int {
	// sort.Search counts from 0, the versions from 1
	return 1 + sort.Search(n, func(i int) bool { return isBadVersion(i + 1) })
}

// LeetCode 153, Find Minimum in Rotated Sorted Array: the first value not above the last one.
func findMin(nums []int) int {
	last := nums[len(nums)-1]
	// front part: above last (false); back part: not above it (true)
	return nums[sort.Search(len(nums), func(i int) bool { return nums[i] <= last })]
}

// LeetCode 33, Search in Rotated Sorted Array: one half is always sorted.
func search(nums []int, target int) int {
	lo, hi := 0, len(nums)-1
	for lo <= hi {
		mid := lo + (hi-lo)/2
		if nums[mid] == target {
			return mid
		}
		if nums[lo] <= nums[mid] { // the left half is sorted
			if nums[lo] <= target && target < nums[mid] {
				hi = mid - 1
			} else {
				lo = mid + 1
			}
		} else { // the right half is sorted
			if nums[mid] < target && target <= nums[hi] {
				lo = mid + 1
			} else {
				hi = mid - 1
			}
		}
	}
	return -1
}

// LeetCode 875, Koko Eating Bananas: binary search on the answer, the speed.
func minEatingSpeed(piles []int, h int) int {
	// index i stands for speed i+1; the largest pile is always fast enough
	return 1 + sort.Search(slices.Max(piles)-1, func(i int) bool {
		speed, hours := i+1, 0
		for _, p := range piles {
			hours += (p + speed - 1) / speed // divide and round up
		}
		return hours <= h
	})
}

type entry struct {
	time  int
	value string
}

// TimeMap is LeetCode 981, Time Based Key-Value Store: a sorted slice per key.
type TimeMap struct {
	log map[string][]entry // sorted by time, because timestamps only grow
}

// Constructor returns an empty TimeMap.
func Constructor() TimeMap {
	return TimeMap{log: map[string][]entry{}}
}

// Set stores a value, O(1): the timestamps of a key arrive in rising order.
func (m *TimeMap) Set(key string, value string, timestamp int) {
	m.log[key] = append(m.log[key], entry{timestamp, value})
}

// Get returns the latest value at or before timestamp, or "", in O(log n).
func (m *TimeMap) Get(key string, timestamp int) string {
	entries := m.log[key] // nil for an unknown key: the search then returns 0
	i := sort.Search(len(entries), func(i int) bool { return entries[i].time > timestamp })
	if i == 0 {
		return ""
	}
	return entries[i-1].value
}
