// Package dsa05 holds the Go templates of the DSA lesson "Sliding window".
//
// Lesson: 08-dsa/05_sliding_window.ipynb, section "In Go". Run: go test ./solutions/dsa_05...
package dsa05

// LeetCode 643, Maximum Average Subarray I: a fixed window, one number in and one out.
func findMaxAverage(nums []int, k int) float64 {
	window := 0
	for _, x := range nums[:k] {
		window += x
	}
	best := window
	for right := k; right < len(nums); right++ {
		window += nums[right] - nums[right-k]
		best = max(best, window)
	}
	return float64(best) / float64(k) // convert first, then divide
}

// LeetCode 3, Longest Substring Without Repeating Characters: the longest valid window.
func lengthOfLongestSubstring(s string) int {
	var inWindow [256]bool // one flag per byte value: no map needed
	left, best := 0, 0
	for right := range len(s) {
		for inWindow[s[right]] {
			inWindow[s[left]] = false // shrink until the letter is gone
			left++
		}
		inWindow[s[right]] = true
		best = max(best, right-left+1)
	}
	return best
}

// LeetCode 209, Minimum Size Subarray Sum: the shortest valid window (positive numbers).
func minSubArrayLen(target int, nums []int) int {
	left, total, best := 0, 0, len(nums)+1 // longer than any window
	for right, x := range nums {
		total += x
		for total >= target {
			best = min(best, right-left+1) // note the length before shrinking
			total -= nums[left]
			left++
		}
	}
	if best > len(nums) {
		return 0
	}
	return best
}

// LeetCode 438, Find All Anagrams in a String: a fixed window of 26 counters.
func findAnagrams(s string, p string) []int {
	var need, window [26]int
	for i := range len(p) {
		need[p[i]-'a']++
	}
	var starts []int
	for right := range len(s) {
		window[s[right]-'a']++ // one letter in
		if right >= len(p) {
			window[s[right-len(p)]-'a']-- // one letter out
		}
		if window == need { // compares all 26 counters; no window shorter than p can match
			starts = append(starts, right-len(p)+1)
		}
	}
	return starts
}

// LeetCode 239, Sliding Window Maximum: a deque of indexes whose values get smaller, O(n).
func maxSlidingWindow(nums []int, k int) []int {
	var dq []int // indexes; nums[dq[0]] is the maximum of the window
	out := make([]int, 0, len(nums)-k+1)
	for i, x := range nums {
		for len(dq) > 0 && nums[dq[len(dq)-1]] <= x {
			dq = dq[:len(dq)-1] // x is newer and at least as large
		}
		dq = append(dq, i)
		if dq[0] == i-k {
			dq = dq[1:] // the oldest index has left the window
		}
		if i >= k-1 {
			out = append(out, nums[dq[0]])
		}
	}
	return out
}
