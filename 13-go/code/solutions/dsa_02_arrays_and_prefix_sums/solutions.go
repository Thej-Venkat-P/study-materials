// Package dsa02 holds the Go templates of the DSA lesson "Arrays and prefix sums".
//
// Lesson: 08-dsa/02_arrays_and_prefix_sums.ipynb, section "In Go". Run: go test ./solutions/dsa_02...
package dsa02

import "math"

// LeetCode 238, Product of Array Except Self: product before times product after, no division.
func productExceptSelf(nums []int) []int {
	out := make([]int, len(nums))
	left := 1
	for i, x := range nums {
		out[i] = left // product of everything before i
		left *= x
	}
	right := 1
	for i := len(nums) - 1; i >= 0; i-- {
		out[i] *= right // times the product of everything after i
		right *= nums[i]
	}
	return out
}

// LeetCode 560, Subarray Sum Equals K: prefix sums and a map of counts, O(n).
func subarraySum(nums []int, k int) int {
	seen := map[int]int{0: 1} // the empty prefix
	prefix, count := 0, 0
	for _, x := range nums {
		prefix += x
		count += seen[prefix-k] // look up first: a missing key gives 0
		seen[prefix]++
	}
	return count
}

// LeetCode 1109, Corporate Flight Bookings: a difference array, O(n + bookings).
func corpFlightBookings(bookings [][]int, n int) []int {
	diff := make([]int, n+1) // one extra slot, because last may be n
	for _, b := range bookings {
		first, last, seats := b[0], b[1], b[2] // flights are numbered from 1
		diff[first-1] += seats
		diff[last] -= seats
	}
	for i := 1; i < n; i++ {
		diff[i] += diff[i-1] // running total, in place
	}
	return diff[:n]
}

// LeetCode 53, Maximum Subarray (Kadane): extend the run or start a new one, O(n).
func maxSubArray(nums []int) int {
	best, cur := nums[0], nums[0] // not 0: all numbers may be negative
	for _, x := range nums[1:] {
		cur = max(x, cur+x)
		best = max(best, cur)
	}
	return best
}

// LeetCode 8, String to Integer (atoi): spaces, a sign, digits, then clamp to 32 bits.
func myAtoi(s string) int {
	i := 0
	for i < len(s) && s[i] == ' ' {
		i++
	}
	sign := 1
	if i < len(s) && (s[i] == '+' || s[i] == '-') {
		if s[i] == '-' {
			sign = -1
		}
		i++
	}
	value := 0
	for ; i < len(s) && '0' <= s[i] && s[i] <= '9'; i++ {
		value = value*10 + int(s[i]-'0')
		if value > math.MaxInt32 {
			break // already out of range: stop before int itself overflows
		}
	}
	return min(max(sign*value, math.MinInt32), math.MaxInt32)
}
