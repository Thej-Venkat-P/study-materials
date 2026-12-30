// Package d03 holds the solutions for "Binary search and sorted data".
package d03

import (
	"slices"
	"sort"
)

// LeetCode 35, Search Insert Position.
func searchInsert(nums []int, target int) int {
	i, _ := slices.BinarySearch(nums, target)
	return i
}

// LeetCode 69, Sqrt(x).
func mySqrt(x int) int {
	// the first i whose square is too large, minus one
	return sort.Search(x+1, func(i int) bool { return i*i > x }) - 1
}

// LeetCode 34, Find First and Last Position of Element in Sorted Array.
func searchRange(nums []int, target int) []int {
	first, found := slices.BinarySearch(nums, target)
	if !found {
		return []int{-1, -1}
	}
	end := sort.Search(len(nums), func(i int) bool { return nums[i] > target })
	return []int{first, end - 1}
}

// LeetCode 1011, Capacity To Ship Packages Within D Days.
func shipWithinDays(weights []int, days int) int {
	lo, hi := 0, 0
	for _, w := range weights {
		lo = max(lo, w) // the heaviest package must fit
		hi += w         // everything on one day
	}
	fits := func(capacity int) bool {
		needed, load := 1, 0
		for _, w := range weights {
			if load+w > capacity {
				needed++
				load = 0
			}
			load += w
		}
		return needed <= days
	}
	for lo < hi {
		mid := lo + (hi-lo)/2
		if fits(mid) {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	return lo
}

type entry struct {
	time  int
	value string
}

// TimeMap is LeetCode 981, Time Based Key-Value Store.
type TimeMap struct {
	log map[string][]entry // sorted by time, because timestamps only grow
}

func Constructor() TimeMap {
	return TimeMap{log: map[string][]entry{}}
}

func (m *TimeMap) Set(key string, value string, timestamp int) {
	m.log[key] = append(m.log[key], entry{timestamp, value})
}

func (m *TimeMap) Get(key string, timestamp int) string {
	entries := m.log[key]
	i := sort.Search(len(entries), func(i int) bool { return entries[i].time > timestamp })
	if i == 0 {
		return ""
	}
	return entries[i-1].value
}

// LeetCode 33, Search in Rotated Sorted Array.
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
