// Package b03 holds the exercises for "Control flow and functions".
// Replace the lines marked with TODO, then run
//
//	go test ./exercises/b03...
package b03

// Grade returns "A" from 90 points, "B" from 75, "C" from 50, and "F" below that.
func Grade(points int) string {
	return "" // TODO: exercise 1
}

// SumDigits returns the sum of the decimal digits of n, for n >= 0.
func SumDigits(n int) int {
	return -1 // TODO: exercise 2
}

// MinMax returns the smallest and the largest number. ok is false if there are no numbers.
func MinMax(nums ...int) (lowest, highest int, ok bool) {
	return 0, 0, false // TODO: exercise 3
}

// Until returns the words before the first "stop" and leaves out empty words. This code has a bug.
func Until(words []string) []string { // TODO: exercise 4, find the bug and repair it
	var out []string
	for _, w := range words {
		switch w {
		case "":
			continue
		case "stop":
			break
		default:
			out = append(out, w)
		}
	}
	return out
}

// Apply returns a new slice. Every number of nums has gone through all functions, in the given order.
func Apply(nums []int, fs ...func(int) int) []int {
	return nil // TODO: exercise 5
}

// Primes returns all prime numbers up to and including limit.
func Primes(limit int) []int {
	return nil // TODO: exercise 6
}
