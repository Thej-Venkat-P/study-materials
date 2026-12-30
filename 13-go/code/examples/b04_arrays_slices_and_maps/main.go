// Arrays, slices and maps: a runnable tour of the lesson.
//
//	go run ./examples/b04...
package main

import (
	"encoding/json"
	"fmt"
	"maps"
	"slices"
	"strings"
	"unsafe"
)

type point struct{ x, y int }

func main() {
	arrays()
	header()
	sharing()
	growth()
	independent()
	nilAndEmpty()
	functions()
	slicesPackage()
	mapBasics()
	mapPatterns()
}

func arrays() {
	fmt.Println("== 1. arrays are values ==")
	a := [3]int{10, 20, 30}
	b := a // copies all three numbers
	b[0] = 99
	fmt.Println(a, b, a == b)
	fmt.Printf("%T has %d bytes, %T has %d bytes\n", a, unsafe.Sizeof(a), [4]int{}, unsafe.Sizeof([4]int{}))
}

func header() {
	fmt.Println("\n== 2. a slice is a small header ==")
	s := []int{10, 20, 30, 40, 50}
	mid := s[1:3]
	show("s", s)
	show("mid", mid)
	fmt.Println("header:", unsafe.Sizeof(s), "bytes")
	fmt.Println("mid[:4] =", mid[:4]) // reslicing may go up to the capacity
}

func show(name string, s []int) {
	fmt.Printf("%-4s len=%d cap=%d %v\n", name, len(s), cap(s), s)
}

func sharing() {
	fmt.Println("\n== 3. two slices, one array ==")
	s := []int{10, 20, 30, 40, 50}
	mid := s[1:3]
	mid[0] = 99
	fmt.Println("after mid[0] = 99:     ", s)
	mid = append(mid, 77) // room is left, so this writes into s[3]
	fmt.Println("after append(mid, 77): ", s)
	mid = append(mid, 78, 79) // no room: append moves mid to a new array
	mid[0] = 0
	fmt.Println("after two more appends:", s)
	show("mid", mid)
}

var kept []int // a package variable: its array can't live on the stack

func growth() {
	fmt.Println("\n== 4. how the capacity grows ==")
	var local []int
	var localCaps, keptCaps []int
	for i := range 2000 {
		local = append(local, i)
		localCaps = note(localCaps, cap(local))
		kept = append(kept, i)
		keptCaps = note(keptCaps, cap(kept))
	}
	fmt.Println("local:", localCaps)
	fmt.Println("kept: ", keptCaps)
	t := make([]int, 0, 2000) // length 0, room for 2000
	fmt.Println("make: ", len(t), cap(t))
}

// note adds c to caps if it differs from the last value.
func note(caps []int, c int) []int {
	if len(caps) == 0 || caps[len(caps)-1] != c {
		caps = append(caps, c)
	}
	return caps
}

func independent() {
	fmt.Println("\n== 5. three ways to stop sharing ==")
	s := []int{10, 20, 30, 40, 50}

	c := slices.Clone(s[1:3]) // a new array
	c[0] = 99

	d := make([]int, 2)
	n := copy(d, s[1:3]) // copies min(len(d), len(src)) values
	d[0] = 88

	limited := s[1:3:3] // the third number limits the capacity
	limited = append(limited, 77)

	fmt.Println("s      ", s)
	fmt.Println("clone  ", c)
	fmt.Println("copy   ", d, "copied", n)
	fmt.Println("limited", limited)
}

func nilAndEmpty() {
	fmt.Println("\n== 6. nil and empty slices ==")
	var none []int
	empty := []int{}
	fmt.Println(none == nil, empty == nil, len(none), len(empty))
	none = append(none, 1) // works on a nil slice
	fmt.Println(none)
	first, _ := json.Marshal([]int(nil))
	second, _ := json.Marshal([]int{})
	fmt.Println("as JSON:", string(first), string(second))
}

func double(s []int) {
	for i := range s {
		s[i] *= 2 // changes the array that the caller sees
	}
}

func addWrong(s []int) {
	s = append(s, 100) // changes only the local copy of the header
	_ = s
}

func add(s []int) []int {
	return append(s, 100)
}

func functions() {
	fmt.Println("\n== 7. slices and functions ==")
	s := []int{1, 2, 3}
	double(s)
	addWrong(s)
	fmt.Println(s)
	s = add(s)
	fmt.Println(s)
}

func slicesPackage() {
	fmt.Println("\n== 8. the slices package ==")
	s := []int{5, 2, 8, 2, 9}
	slices.Sort(s)
	fmt.Println(s, slices.Contains(s, 8), slices.Index(s, 9), slices.Max(s))
	s = slices.Compact(s) // removes equal neighbours
	s = slices.Insert(s, 1, 3, 4)
	fmt.Println(s)
	s = slices.Delete(s, 0, 2) // removes s[0] and s[1]
	fmt.Println(s)
	i, found := slices.BinarySearch(s, 7)
	fmt.Println(i, found)
}

func mapBasics() {
	fmt.Println("\n== 9. maps ==")
	stock := map[string]int{"tea": 4, "coffee": 0}
	fmt.Println(stock["tea"], stock["coffee"], stock["milk"])
	n, ok := stock["milk"]
	fmt.Println(n, ok)
	stock["milk"] = 7
	delete(stock, "tea")
	delete(stock, "tea") // deleting a missing key is fine
	fmt.Println(len(stock), stock)

	var broken map[string]int
	fmt.Println(broken["x"], len(broken)) // reading a nil map works
	defer func() { fmt.Println("panic:", recover()) }()
	//lint:ignore SA5000 the panic is what we want to see
	broken["x"] = 1
}

func mapPatterns() {
	fmt.Println("\n== 10. three patterns ==")
	words := strings.Fields("the cat and the dog and the bird")

	counts := map[string]int{}
	for _, w := range words {
		counts[w]++
	}
	for _, w := range slices.Sorted(maps.Keys(counts)) {
		fmt.Print(w, "=", counts[w], " ")
	}
	fmt.Println()

	byLength := map[int][]string{}
	for _, w := range words {
		byLength[len(w)] = append(byLength[len(w)], w)
	}
	fmt.Println(byLength)

	seen := map[point]struct{}{}
	for _, p := range []point{{1, 2}, {3, 4}, {1, 2}} {
		seen[p] = struct{}{}
	}
	_, ok := seen[point{3, 4}]
	fmt.Println(len(seen), ok)
}
