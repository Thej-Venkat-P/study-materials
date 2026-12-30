// Package dsa22 holds the Go templates of the DSA lesson "Bit manipulation and math".
//
// Lesson: 08-dsa/22_bit_manipulation_and_math.ipynb, section "In Go". Run: go test ./solutions/dsa_22...
package dsa22

import (
	"math/bits"
	"slices"
)

// LeetCode 136, Single Number: XOR cancels every pair.
func singleNumber(nums []int) int {
	single := 0
	for _, x := range nums {
		single ^= x
	}
	return single
}

// LeetCode 191, Number of 1 Bits, by hand. The built-in way is bits.OnesCount.
func hammingWeight(n int) int {
	count := 0
	for x := uint32(n); x != 0; x &= x - 1 { // clears the lowest one
		count++
	}
	return count
}

// LeetCode 371, Sum of Two Integers, without +: add without carry, then add the carry.
func getSum(a int, b int) int {
	for b != 0 {
		a, b = a^b, (a&b)<<1 // the carry falls off at the top bit
	}
	return a
}

// LeetCode 48, Rotate Image: mirror at the diagonal, then turn every row around.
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

// mulMod returns a*b mod m. The product has 128 bits, in the two halves hi and lo.
func mulMod(a, b, m uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	return bits.Rem64(hi, lo, m)
}

// modPow returns base^exp mod m with O(log exp) multiplications, for m >= 1.
func modPow(base, exp, m uint64) uint64 {
	result := 1 % m
	for base %= m; exp > 0; exp >>= 1 {
		if exp&1 == 1 {
			result = mulMod(result, base, m) // this bit of the exponent is set
		}
		base = mulMod(base, base, m) // base^1, base^2, base^4, base^8, ...
	}
	return result
}
