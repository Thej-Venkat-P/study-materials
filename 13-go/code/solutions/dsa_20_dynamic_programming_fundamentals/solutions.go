// Package dsa20 holds the Go templates of the DSA lesson "Dynamic programming fundamentals".
//
// Lesson: 08-dsa/20_dynamic_programming_fundamentals.ipynb, section "In Go". Run: go test ./solutions/dsa_20...
package dsa20

import "slices"

// LeetCode 70, Climbing Stairs: top-down with a memo.
func climbStairs(n int) int {
	memo := make([]int, n+1) // 0 = not computed yet; a real answer is never 0
	var ways func(n int) int
	ways = func(n int) int {
		if n <= 1 {
			return 1
		}
		if memo[n] == 0 {
			memo[n] = ways(n-1) + ways(n-2)
		}
		return memo[n]
	}
	return ways(n)
}

// LeetCode 198, House Robber: two rolling values instead of a table.
func rob(nums []int) int {
	twoBack, oneBack := 0, 0
	for _, money := range nums {
		twoBack, oneBack = oneBack, max(oneBack, twoBack+money)
	}
	return oneBack
}

// LeetCode 322, Coin Change: bottom-up, the fewest coins for every amount.
func coinChange(coins []int, amount int) int {
	impossible := amount + 1 // more coins than any real answer
	fewest := slices.Repeat([]int{impossible}, amount+1)
	fewest[0] = 0
	for a := 1; a <= amount; a++ {
		for _, c := range coins {
			if c <= a {
				fewest[a] = min(fewest[a], fewest[a-c]+1)
			}
		}
	}
	if fewest[amount] == impossible {
		return -1
	}
	return fewest[amount]
}

// LeetCode 91, Decode Ways: the last letter used one digit or two.
func numDecodings(s string) int {
	twoBack, oneBack := 0, 1 // the empty prefix has one decoding
	for i := range len(s) {
		ways := 0
		if s[i] != '0' {
			ways += oneBack
		}
		if i > 0 && (s[i-1] == '1' || s[i-1] == '2' && s[i] <= '6') {
			ways += twoBack // 10 to 26
		}
		twoBack, oneBack = oneBack, ways
	}
	return oneBack
}

// LeetCode 139, Word Break: can[i] says whether the first i bytes can be split into words.
func wordBreak(s string, wordDict []string) bool {
	can := make([]bool, len(s)+1)
	can[0] = true
	for i := 1; i <= len(s); i++ {
		for _, w := range wordDict {
			start := i - len(w)
			if start >= 0 && can[start] && s[start:i] == w { // slicing a string copies nothing
				can[i] = true
				break
			}
		}
	}
	return can[len(s)]
}
