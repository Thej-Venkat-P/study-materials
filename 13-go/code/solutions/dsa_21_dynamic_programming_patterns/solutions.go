// Package dsa21 holds the Go templates of the DSA lesson "Dynamic programming patterns".
//
// Lesson: 08-dsa/21_dynamic_programming_patterns.ipynb, section "In Go". Run: go test ./solutions/dsa_21...
package dsa21

import (
	"math"
	"slices"
)

// LeetCode 416, Partition Equal Subset Sum: 0/1 knapsack, so the sums run backwards.
func canPartition(nums []int) bool {
	total := 0
	for _, x := range nums {
		total += x
	}
	if total%2 != 0 {
		return false
	}
	half := total / 2
	reach := make([]bool, half+1) // reach[s]: some numbers add up to s
	reach[0] = true
	for _, x := range nums {
		for s := half; s >= x; s-- {
			reach[s] = reach[s] || reach[s-x] // still the value from before x
		}
	}
	return reach[half]
}

// LeetCode 300, Longest Increasing Subsequence: tails[k] is the smallest end of a run of k+1.
func lengthOfLIS(nums []int) int {
	var tails []int
	for _, x := range nums {
		k, _ := slices.BinarySearch(tails, x) // the first place with a value >= x
		if k == len(tails) {
			tails = append(tails, x)
		} else {
			tails[k] = x
		}
	}
	return len(tails)
}

// LeetCode 72, Edit Distance: two rolling rows instead of the full table.
func minDistance(word1 string, word2 string) int {
	prev, cur := make([]int, len(word2)+1), make([]int, len(word2)+1)
	for j := range prev {
		prev[j] = j
	}
	for i := range len(word1) {
		cur[0] = i + 1
		for j := range len(word2) {
			if word1[i] == word2[j] {
				cur[j+1] = prev[j]
			} else {
				cur[j+1] = 1 + min(prev[j], prev[j+1], cur[j]) // replace, delete, insert
			}
		}
		prev, cur = cur, prev // two rows, and they change roles
	}
	return prev[len(word2)]
}

// LeetCode 312, Burst Balloons: interval DP over the balloon that bursts last.
func maxCoins(nums []int) int {
	v := slices.Concat([]int{1}, nums, []int{1})
	n := len(v)
	best := make([][]int, n) // best[l][r]: the coins from the balloons between l and r
	for l := range best {
		best[l] = make([]int, n)
	}
	for width := 2; width < n; width++ {
		for l := range n - width {
			r := l + width
			for k := l + 1; k < r; k++ { // k bursts last, next to l and r
				best[l][r] = max(best[l][r], best[l][k]+best[k][r]+v[l]*v[k]*v[r])
			}
		}
	}
	return best[0][n-1]
}

// LeetCode 309, Buy and Sell Stock with Cooldown: three states for each day.
func maxProfit(prices []int) int {
	hold, sold, rest := math.MinInt, 0, 0
	for _, p := range prices {
		// all three right sides use yesterday's values
		hold, sold, rest = max(hold, rest-p), hold+p, max(rest, sold)
	}
	return max(sold, rest)
}
