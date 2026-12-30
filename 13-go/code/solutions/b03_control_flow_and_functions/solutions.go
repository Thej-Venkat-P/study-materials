// Package b03 holds the reference solutions for "Control flow and functions".
package b03

// Grade returns "A" from 90 points, "B" from 75, "C" from 50, and "F" below that.
func Grade(points int) string {
	switch {
	case points >= 90:
		return "A"
	case points >= 75:
		return "B"
	case points >= 50:
		return "C"
	default:
		return "F"
	}
}

// SumDigits returns the sum of the decimal digits of n, for n >= 0.
func SumDigits(n int) int {
	sum := 0
	for n > 0 {
		sum += n % 10
		n /= 10
	}
	return sum
}

// MinMax returns the smallest and the largest number. ok is false if there are no numbers.
func MinMax(nums ...int) (lowest, highest int, ok bool) {
	if len(nums) == 0 {
		return 0, 0, false
	}
	lowest, highest = nums[0], nums[0]
	for _, n := range nums[1:] {
		lowest = min(lowest, n)
		highest = max(highest, n)
	}
	return lowest, highest, true
}

// Until returns the words before the first "stop" and leaves out empty words.
func Until(words []string) []string {
	var out []string
loop:
	for _, w := range words {
		switch w {
		case "":
			continue
		case "stop":
			break loop
		default:
			out = append(out, w)
		}
	}
	return out
}

// Apply returns a new slice. Every number of nums has gone through all functions, in the given order.
func Apply(nums []int, fs ...func(int) int) []int {
	out := make([]int, 0, len(nums))
	for _, n := range nums {
		for _, f := range fs {
			n = f(n)
		}
		out = append(out, n)
	}
	return out
}

// Primes returns all prime numbers up to and including limit.
func Primes(limit int) []int {
	var primes []int
candidates:
	for n := 2; n <= limit; n++ {
		for _, p := range primes {
			if p*p > n {
				break
			}
			if n%p == 0 {
				continue candidates
			}
		}
		primes = append(primes, n)
	}
	return primes
}
