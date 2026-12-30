// Package d01 holds the solutions for "Complexity and DSA in Go".
package d01

import "math"

// ListNode is a node of a linked list, exactly as LeetCode defines it.
type ListNode struct {
	Val  int
	Next *ListNode
}

// LeetCode 1512, Number of Good Pairs.
func numIdenticalPairs(nums []int) int {
	seen := map[int]int{} // value -> how often so far
	pairs := 0
	for _, n := range nums {
		pairs += seen[n] // n makes a pair with every earlier n
		seen[n]++
	}
	return pairs
}

// LeetCode 1290, Convert Binary Number in a Linked List to Integer.
func getDecimalValue(head *ListNode) int {
	value := 0
	for n := head; n != nil; n = n.Next {
		value = value*2 + n.Val
	}
	return value
}

// LeetCode 219, Contains Duplicate II.
func containsNearbyDuplicate(nums []int, k int) bool {
	last := make(map[int]int, len(nums)) // value -> its latest index
	for i, n := range nums {
		if j, ok := last[n]; ok && i-j <= k {
			return true
		}
		last[n] = i
	}
	return false
}

// LeetCode 7, Reverse Integer.
func reverse(x int) int {
	out := 0
	for x != 0 {
		out = out*10 + x%10 // x%10 is negative if x is negative
		x /= 10
	}
	if out < math.MinInt32 || out > math.MaxInt32 {
		return 0
	}
	return out
}

// LeetCode 50, Pow(x, n).
func myPow(x float64, n int) float64 {
	if n < 0 {
		x, n = 1/x, -n
	}
	out := 1.0
	for n > 0 {
		if n%2 == 1 {
			out *= x
		}
		x *= x
		n /= 2
	}
	return out
}

// LeetCode 1922, Count Good Numbers.
func countGoodNumbers(n int64) int {
	const mod = 1_000_000_007
	power := func(base, exp int64) int64 {
		out := int64(1)
		for exp > 0 {
			if exp%2 == 1 {
				out = out * base % mod
			}
			base = base * base % mod
			exp /= 2
		}
		return out
	}
	even := (n + 1) / 2 // positions 0, 2, 4, ...
	odd := n / 2
	return int(power(5, even) * power(4, odd) % mod)
}
