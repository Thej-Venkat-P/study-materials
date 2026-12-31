// Sieve counts the prime numbers below 10 million. The same algorithm is in sieve.py and sieve.rs.
//
//	go run ./examples/a02.../sieve
package main

import (
	"fmt"
	"slices"
	"time"
)

func countPrimes(n int) int {
	composite := make([]bool, n)
	count := 0
	for i := 2; i < n; i++ {
		if composite[i] {
			continue
		}
		count++
		for j := i * i; j < n; j += i {
			composite[j] = true
		}
	}
	return count
}

func main() {
	const n = 10_000_000
	var times []time.Duration
	count := 0
	for range 7 {
		start := time.Now()
		count = countPrimes(n)
		times = append(times, time.Since(start))
	}
	slices.Sort(times)
	fmt.Printf("Go: %d primes, median %.1f ms\n", count, float64(times[3].Microseconds())/1000)
}
