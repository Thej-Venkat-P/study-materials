// Package d02 holds the solutions for "Slices and sorting for DSA".
package d02

import (
	"cmp"
	"slices"
)

// LeetCode 283, Move Zeroes.
func moveZeroes(nums []int) {
	write := 0
	for read, v := range nums {
		if v != 0 {
			nums[write], nums[read] = nums[read], nums[write]
			write++
		}
	}
}

// LeetCode 977, Squares of a Sorted Array.
func sortedSquares(nums []int) []int {
	out := make([]int, len(nums))
	left, right := 0, len(nums)-1
	for i := len(out) - 1; i >= 0; i-- { // the largest square comes first, at the end
		l, r := nums[left]*nums[left], nums[right]*nums[right]
		if l > r {
			out[i] = l
			left++
		} else {
			out[i] = r
			right--
		}
	}
	return out
}

// LeetCode 56, Merge Intervals.
func merge(intervals [][]int) [][]int {
	slices.SortFunc(intervals, func(a, b []int) int { return cmp.Compare(a[0], b[0]) })
	var out [][]int
	for _, iv := range intervals {
		if len(out) > 0 && iv[0] <= out[len(out)-1][1] {
			last := out[len(out)-1] // shares memory with out
			last[1] = max(last[1], iv[1])
		} else {
			out = append(out, slices.Clone(iv))
		}
	}
	return out
}

// LeetCode 209, Minimum Size Subarray Sum.
func minSubArrayLen(target int, nums []int) int {
	best := len(nums) + 1 // longer than any window
	sum, left := 0, 0
	for right, v := range nums {
		sum += v
		for sum >= target { // valid: note the length, then shrink
			best = min(best, right-left+1)
			sum -= nums[left]
			left++
		}
	}
	if best > len(nums) {
		return 0
	}
	return best
}

// LeetCode 48, Rotate Image.
func rotate(matrix [][]int) {
	for r := range matrix {
		for c := r + 1; c < len(matrix); c++ {
			matrix[r][c], matrix[c][r] = matrix[c][r], matrix[r][c]
		}
	}
	for _, row := range matrix {
		slices.Reverse(row)
	}
}

// LeetCode 15, 3Sum.
func threeSum(nums []int) [][]int {
	slices.Sort(nums)
	var out [][]int
	for i := 0; i < len(nums)-2; i++ {
		if i > 0 && nums[i] == nums[i-1] {
			continue // this first number was done already
		}
		left, right := i+1, len(nums)-1
		for left < right {
			sum := nums[i] + nums[left] + nums[right]
			switch {
			case sum < 0:
				left++
			case sum > 0:
				right--
			default:
				out = append(out, []int{nums[i], nums[left], nums[right]})
				left++
				for left < right && nums[left] == nums[left-1] {
					left++ // skip equal second numbers
				}
			}
		}
	}
	return out
}
