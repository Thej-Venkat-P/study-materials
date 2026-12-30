// Package d01 holds the exercises for "Complexity and DSA in Go".
// The functions have the names and types of the LeetCode problems, so you can paste them there.
//
//	go test ./exercises/d01...
package d01

// ListNode is a node of a linked list, exactly as LeetCode defines it.
type ListNode struct {
	Val  int
	Next *ListNode
}

// LeetCode 1512: how many pairs i < j have nums[i] == nums[j]? Use one loop.
func numIdenticalPairs(nums []int) int {
	return 0 // TODO: exercise 1
}

// LeetCode 1290: the list holds the digits of a binary number, highest digit first.
func getDecimalValue(head *ListNode) int {
	return 0 // TODO: exercise 2
}

// LeetCode 219: are there two equal values whose indexes differ by at most k?
// The code is correct, but too slow for the judge.
func containsNearbyDuplicate(nums []int, k int) bool { // TODO: exercise 3, make it O(n)
	for i := range nums {
		for j := i + 1; j < len(nums) && j-i <= k; j++ {
			if nums[i] == nums[j] {
				return true
			}
		}
	}
	return false
}

// LeetCode 7: reverse the decimal digits of x. If the result doesn't fit into 32 bits, return 0.
func reverse(x int) int {
	return 0 // TODO: exercise 4
}

// LeetCode 50: x to the power of n, without math.Pow. n may be negative and very large.
func myPow(x float64, n int) float64 {
	return 0 // TODO: exercise 5
}

// LeetCode 1922: count the strings of n digits with an even digit at every even index
// and a prime digit (2, 3, 5, 7) at every odd index, modulo 1_000_000_007.
func countGoodNumbers(n int64) int {
	return 0 // TODO: exercise 6
}
