// Package dsa04 holds the Go templates of the DSA lesson "Two pointers".
//
// Lesson: 08-dsa/04_two_pointers.ipynb, section "In Go". Run: go test ./solutions/dsa_04...
package dsa04

import "slices"

// LeetCode 167, Two Sum II: opposite ends of a sorted slice, the answer counts from 1.
func twoSum(numbers []int, target int) []int {
	left, right := 0, len(numbers)-1
	for left < right {
		switch sum := numbers[left] + numbers[right]; {
		case sum < target:
			left++
		case sum > target:
			right--
		default:
			return []int{left + 1, right + 1}
		}
	}
	return nil
}

// LeetCode 15, 3Sum: sort, fix the first value, opposite ends on the rest, O(n²).
func threeSum(nums []int) [][]int {
	slices.Sort(nums)
	var out [][]int
	for i := 0; i < len(nums)-2; i++ {
		if i > 0 && nums[i] == nums[i-1] {
			continue // this first number was done already
		}
		left, right := i+1, len(nums)-1
		for left < right {
			switch sum := nums[i] + nums[left] + nums[right]; {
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

// LeetCode 11, Container With Most Water: move the shorter line inward, O(n).
func maxArea(height []int) int {
	left, right, best := 0, len(height)-1, 0
	for left < right {
		best = max(best, (right-left)*min(height[left], height[right]))
		if height[left] < height[right] {
			left++
		} else {
			right--
		}
	}
	return best
}

// LeetCode 75, Sort Colors: the Dutch national flag, in place in one pass.
func sortColors(nums []int) {
	low, mid, high := 0, 0, len(nums) // nums[high:] holds the 2s
	for mid < high {
		switch nums[mid] {
		case 0:
			nums[low], nums[mid] = nums[mid], nums[low]
			low++
			mid++
		case 1:
			mid++
		default:
			high--
			nums[mid], nums[high] = nums[high], nums[mid] // mid stays: look at the new value
		}
	}
}

// LeetCode 42, Trapping Rain Water: opposite ends with running maxima, O(1) space.
func trap(height []int) int {
	left, right := 0, len(height)-1
	leftMax, rightMax, water := 0, 0, 0
	for left < right {
		if height[left] < height[right] {
			leftMax = max(leftMax, height[left])
			water += leftMax - height[left]
			left++
		} else {
			rightMax = max(rightMax, height[right])
			water += rightMax - height[right]
			right--
		}
	}
	return water
}
