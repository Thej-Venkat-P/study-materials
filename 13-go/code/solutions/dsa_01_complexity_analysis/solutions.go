// Package dsa01 holds the Go templates of the DSA lesson "Complexity analysis".
//
// Lesson: 08-dsa/01_complexity_analysis.ipynb, section "In Go". Run: go test ./solutions/dsa_01...
package dsa01

// LeetCode 217, Contains Duplicate: a set of what we've seen, O(n) on average.
func containsDuplicate(nums []int) bool {
	seen := make(map[int]struct{}, len(nums)) // a set; the size hint avoids regrowing
	for _, x := range nums {
		if _, ok := seen[x]; ok {
			return true
		}
		seen[x] = struct{}{}
	}
	return false
}

// LeetCode 509, Fibonacci Number: keep the last two numbers, O(n) time, O(1) space.
func fib(n int) int {
	a, b := 0, 1
	for range n {
		a, b = b, a+b
	}
	return a
}

// LeetCode 1342, Number of Steps to Reduce a Number to Zero: halve or subtract, O(log num).
func numberOfSteps(num int) int {
	steps := 0
	for ; num > 0; steps++ {
		if num%2 == 0 {
			num /= 2
		} else {
			num--
		}
	}
	return steps
}

// LeetCode 1512, Number of Good Pairs: count the earlier equal values, O(n).
func numIdenticalPairs(nums []int) int {
	seen := map[int]int{} // value -> how often so far
	pairs := 0
	for _, x := range nums {
		pairs += seen[x] // x makes a pair with every earlier x
		seen[x]++
	}
	return pairs
}

// LeetCode 50, Pow(x, n): square the base and halve the exponent, O(log n).
func myPow(x float64, n int) float64 {
	if n < 0 {
		x, n = 1/x, -n // safe: LeetCode's n has 32 bits, int has 64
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
