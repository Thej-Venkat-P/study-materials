// Maps and sets: a runnable tour of the lesson.
//
//	go run ./examples/d05...
//	go test -bench . ./examples/d05...   (the timings of section 2)
package main

import (
	"fmt"
	"maps"
	"math"
	"slices"
)

func main() {
	keys()
	sets()
	remembering()
	prefixSums()
	order()
	emptying()
	nested()
}

type cell struct{ row, col int }

func keys() {
	fmt.Println("== 3. what can be a key ==")
	visited := map[cell]bool{}
	visited[cell{2, 3}] = true
	fmt.Println(visited[cell{2, 3}], visited[cell{3, 2}])

	lines := map[[3]int]int{} // equal rows are equal keys
	for _, row := range [][]int{{1, 2, 3}, {4, 5, 6}, {1, 2, 3}} {
		lines[[3]int(row)]++
	}
	fmt.Println(lines[[3]int{1, 2, 3}])

	a, b := &cell{1, 1}, &cell{1, 1}
	byPointer := map[*cell]string{a: "a"}
	fmt.Println(*a == *b, byPointer[b] == "")

	odd := map[float64]int{}
	odd[math.NaN()]++
	odd[math.NaN()]++
	fmt.Println(len(odd)) // NaN != NaN
}

func intersect(a, b map[int]bool) []int {
	var out []int
	for v := range a {
		if b[v] {
			out = append(out, v)
		}
	}
	slices.Sort(out)
	return out
}

func sets() {
	fmt.Println("\n== 4. sets ==")
	seen := map[int]bool{}
	for _, v := range []int{3, 1, 3, 2, 1} {
		if seen[v] {
			fmt.Print(v, " again, ")
		}
		seen[v] = true
	}
	fmt.Println(len(seen), "different values")

	a := map[int]bool{1: true, 2: true, 3: true}
	b := map[int]bool{2: true, 3: true, 4: true}
	fmt.Println("both:", intersect(a, b))
	either := maps.Clone(a)
	maps.Copy(either, b)
	fmt.Println("either:", slices.Sorted(maps.Keys(either)))
	fmt.Println(maps.Equal(a, map[int]bool{3: true, 2: true, 1: true}))
}

func remembering() {
	fmt.Println("\n== 5. what a map remembers ==")
	s := "abcab"
	first, last := map[rune]int{}, map[rune]int{}
	for i, c := range s {
		if _, ok := first[c]; !ok {
			first[c] = i
		}
		last[c] = i
	}
	fmt.Println(first['a'], last['a'], first['c'], last['c'])
}

// LeetCode 560, Subarray Sum Equals K.
func subarraySum(nums []int, k int) int {
	count := map[int]int{0: 1} // sum so far -> how often; the empty start counts
	sum, total := 0, 0
	for _, v := range nums {
		sum += v
		total += count[sum-k] // every earlier sum that is k smaller begins a hit
		count[sum]++
	}
	return total
}

func prefixSums() {
	fmt.Println("\n== 6. sums up to here, with a map ==")
	fmt.Println(subarraySum([]int{1, 2, 3, -3, 3}, 3))
	fmt.Println(subarraySum([]int{0, 0}, 0))
}

func order() {
	fmt.Println("\n== 7. order ==")
	stock := map[string]int{"tea": 4, "milk": 2, "bread": 7, "salt": 1, "rice": 9}
	starts := map[string]bool{}
	for range 1000 {
		for k := range stock {
			starts[k] = true
			break
		}
	}
	fmt.Println("more than one first key:", len(starts) > 1)

	for _, k := range slices.Sorted(maps.Keys(stock)) {
		fmt.Print(k, "=", stock[k], " ")
	}
	fmt.Println()
	for k, n := range stock {
		if n < 4 {
			delete(stock, k) // allowed while looping
		}
	}
	fmt.Println(stock)
}

func emptying() {
	fmt.Println("\n== 8. clear ==")
	m := map[int]int{1: 1, 2: 2}
	alias := m
	clear(m)
	m[5] = 5
	fmt.Println(alias)
	m = map[int]int{} // a new map; alias keeps the old one
	fmt.Println(len(m), len(alias))
}

func nested() {
	fmt.Println("\n== 9. maps in maps ==")
	graph := map[string]map[string]int{}
	add := func(from, to string, cost int) {
		if graph[from] == nil {
			graph[from] = map[string]int{}
		}
		graph[from][to] = cost
	}
	add("A", "B", 4)
	add("A", "C", 1)
	fmt.Println(graph["A"]["C"], graph["Z"]["C"], len(graph["Z"]))

	flat := map[[2]string]int{} // one map with a pair as key
	flat[[2]string{"A", "B"}] = 4
	fmt.Println(flat[[2]string{"A", "B"}])
}
