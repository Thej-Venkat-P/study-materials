// Binary search and sorted data: a runnable tour of the lesson.
//
//	go run ./examples/d03...
//	go test -bench . ./examples/d03...   (the timings of section 5)
package main

import (
	"cmp"
	"fmt"
	"slices"
	"sort"
)

func main() {
	binarySearch()
	bounds()
	records()
	byHand()
	sortedSlice()
	onTheAnswer()
}

func binarySearch() {
	fmt.Println("== 1. slices.BinarySearch ==")
	s := []int{10, 20, 20, 20, 30}
	for _, target := range []int{20, 25, 5, 99} {
		i, found := slices.BinarySearch(s, target)
		fmt.Println(target, i, found)
	}
}

// lower returns the first index with s[i] >= x.
func lower(s []int, x int) int {
	i, _ := slices.BinarySearch(s, x)
	return i
}

// upper returns the first index with s[i] > x.
func upper(s []int, x int) int {
	return sort.Search(len(s), func(i int) bool { return s[i] > x })
}

func bounds() {
	fmt.Println("\n== 2. lower and upper bound ==")
	s := []int{10, 20, 20, 20, 30}
	fmt.Println(lower(s, 20), upper(s, 20), upper(s, 20)-lower(s, 20))
	fmt.Println(upper(s, 29) - lower(s, 11)) // how many values from 11 to 29?

	x := 25
	if i := upper(s, x) - 1; i >= 0 {
		fmt.Println("floor:", s[i]) // the largest value <= x
	}
	if i := lower(s, x); i < len(s) {
		fmt.Println("ceiling:", s[i]) // the smallest value >= x
	}
}

type event struct {
	time int
	name string
}

func records() {
	fmt.Println("\n== 3. records and other orders ==")
	log := []event{{5, "boot"}, {9, "login"}, {12, "click"}, {20, "logout"}}
	i, found := slices.BinarySearchFunc(log, 12, func(e event, t int) int {
		return cmp.Compare(e.time, t)
	})
	fmt.Println(i, found, log[i].name)

	falling := []int{50, 40, 30, 10}
	i, found = slices.BinarySearchFunc(falling, 30, func(v, t int) int { return cmp.Compare(t, v) })
	fmt.Println(i, found)
	i, found = slices.BinarySearch(falling, 30) // the wrong order: no error, a wrong answer
	fmt.Println(i, found)
}

// first returns the first index in [0, n) for which ok is true, or n.
func first(n int, ok func(i int) bool) int {
	lo, hi := 0, n // the answer is always in [lo, hi]
	for lo < hi {
		mid := lo + (hi-lo)/2
		if ok(mid) {
			hi = mid // mid may be the answer
		} else {
			lo = mid + 1 // mid isn't the answer
		}
	}
	return lo
}

func byHand() {
	fmt.Println("\n== 4. by hand ==")
	s := []int{1, 3, 4, 4, 4, 7, 9}
	i := first(len(s), func(i int) bool {
		fmt.Printf("s[%d] = %d >= 4? %t\n", i, s[i], s[i] >= 4)
		return s[i] >= 4
	})
	fmt.Println("answer:", i)
	fmt.Println(first(len(s), func(i int) bool { return s[i] >= 100 }), first(0, nil))
}

func sortedSlice() {
	fmt.Println("\n== 5. a sorted slice instead of a sorted map ==")
	var s []int
	for _, x := range []int{30, 10, 20, 10} {
		i, _ := slices.BinarySearch(s, x)
		s = slices.Insert(s, i, x)
	}
	fmt.Println(s)
	i, found := slices.BinarySearch(s, 20)
	if found {
		s = slices.Delete(s, i, i+1)
	}
	fmt.Println(s, "smallest:", s[0], "largest:", s[len(s)-1])
}

// LeetCode 875, Koko Eating Bananas.
func minEatingSpeed(piles []int, h int) int {
	fits := func(speed int) bool {
		hours := 0
		for _, p := range piles {
			hours += (p + speed - 1) / speed // rounded up
		}
		return hours <= h
	}
	return 1 + sort.Search(slices.Max(piles), func(i int) bool { return fits(i + 1) })
}

func onTheAnswer() {
	fmt.Println("\n== 6. binary search on the answer ==")
	fmt.Println(minEatingSpeed([]int{3, 6, 7, 11}, 8))
	fmt.Println(minEatingSpeed([]int{30, 11, 23, 4, 20}, 5))
}
