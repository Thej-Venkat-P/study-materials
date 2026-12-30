// Package dsa07 holds the Go templates of the DSA lesson "Sorting algorithms".
//
// Lesson: 08-dsa/07_sorting_algorithms.ipynb, section "In Go". Run: go test ./solutions/dsa_07...
package dsa07

import (
	"cmp"
	"math"
	"math/rand/v2"
	"slices"
	"strconv"
	"strings"
)

// LeetCode 912, Sort an Array: merge sort by hand, O(n log n) and stable.
func sortArray(nums []int) []int {
	if len(nums) <= 1 {
		return nums
	}
	mid := len(nums) / 2
	left, right := sortArray(nums[:mid]), sortArray(nums[mid:])
	out := make([]int, 0, len(nums)) // new memory: left and right may share nums
	i, j := 0, 0
	for i < len(left) && j < len(right) {
		if left[i] <= right[j] { // on a tie take the left one: stable
			out = append(out, left[i])
			i++
		} else {
			out = append(out, right[j])
			j++
		}
	}
	out = append(out, left[i:]...)
	return append(out, right[j:]...)
}

// LeetCode 179, Largest Number: put a before b if the text a+b is larger than b+a.
func largestNumber(nums []int) string {
	parts := make([]string, len(nums))
	for i, x := range nums {
		parts[i] = strconv.Itoa(x)
	}
	slices.SortFunc(parts, func(a, b string) int {
		return cmp.Compare(b+a, a+b) // swapped, so the larger text comes first
	})
	if parts[0] == "0" {
		return "0" // all zeros
	}
	return strings.Join(parts, "")
}

// LeetCode 215, Kth Largest Element in an Array: quickselect, O(n) on average.
func findKthLargest(nums []int, k int) int {
	want := len(nums) - k // its index if nums were sorted
	lo, hi := 0, len(nums)
	for {
		pivot := nums[lo+rand.IntN(hi-lo)]
		// split nums[lo:hi] into smaller, equal and larger than the pivot
		small, i, large := lo, lo, hi
		for i < large {
			switch v := nums[i]; {
			case v < pivot:
				nums[small], nums[i] = nums[i], nums[small]
				small++
				i++
			case v > pivot:
				large--
				nums[i], nums[large] = nums[large], nums[i]
			default:
				i++
			}
		}
		switch {
		case want < small:
			hi = small
		case want >= large:
			lo = large
		default:
			return pivot
		}
	}
}

// LeetCode 1122, Relative Sort Array: counting sort, the values are 0 to 1000.
func relativeSortArray(arr1 []int, arr2 []int) []int {
	var count [1001]int
	for _, x := range arr1 {
		count[x]++
	}
	out := make([]int, 0, len(arr1))
	for _, x := range arr2 {
		for ; count[x] > 0; count[x]-- {
			out = append(out, x)
		}
	}
	for x := range count { // the rest, in rising order
		for ; count[x] > 0; count[x]-- {
			out = append(out, x)
		}
	}
	return out
}

// LeetCode 791, Custom Sort String: a rank per letter, then a stable sort.
func customSortString(order string, s string) string {
	var rank [26]int
	for i := range rank {
		rank[i] = math.MaxInt // letters that aren't in order go last
	}
	for i := range len(order) {
		rank[order[i]-'a'] = i
	}
	out := []byte(s) // a copy that we may change
	slices.SortStableFunc(out, func(a, b byte) int {
		return cmp.Compare(rank[a-'a'], rank[b-'a'])
	})
	return string(out)
}
