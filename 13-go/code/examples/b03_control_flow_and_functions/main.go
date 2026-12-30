// Control flow and functions: a runnable tour of the lesson.
//
//	go run ./examples/b03...
package main

import (
	"fmt"
	"slices"
	"strconv"
	"strings"
)

func main() {
	ifs()
	loops()
	ranges()
	loopVariables()
	switches()
	labels()
	results()
	variadics()
	functionValues()
	defers()
}

func ifs() {
	fmt.Println("== 1. if with a start statement ==")
	for _, text := range []string{"42", "forty"} {
		if n, err := strconv.Atoi(text); err != nil {
			fmt.Println("not a number:", text)
		} else {
			fmt.Println("double:", n*2)
		}
	}
}

func loops() {
	fmt.Println("\n== 2. one for for everything ==")
	for i := 0; i < 3; i++ { // start; condition; step
		fmt.Print(i, " ")
	}
	fmt.Println()

	n := 100
	for n > 10 { // only a condition: this is "while"
		n /= 2
	}
	fmt.Println(n)

	tries := 0
	for { // nothing at all: this is "loop"
		tries++
		if tries == 5 {
			break
		}
	}
	fmt.Println(tries)
}

func ranges() {
	fmt.Println("\n== 3. range ==")
	for i := range 3 {
		fmt.Print(i, " ")
	}
	fmt.Println()

	names := []string{"Ada", "Bob"}
	for i, name := range names {
		fmt.Print(i, "=", name, " ")
	}
	fmt.Println()

	for _, name := range names { // only the value
		fmt.Print(name, " ")
	}
	for i := range names { // only the index
		fmt.Print(i, " ")
	}
	fmt.Println()
}

func loopVariables() {
	fmt.Println("\n== 4. every round has its own variable ==")
	var prints []func()
	for i := 0; i < 3; i++ {
		prints = append(prints, func() { fmt.Print(i, " ") })
	}
	for _, p := range prints {
		p()
	}
	fmt.Println()
}

func kind(day string) string {
	switch day {
	case "Sat", "Sun":
		return "weekend"
	case "Fri":
		return "nearly there"
	default:
		return "workday"
	}
}

func size(n int) string {
	switch {
	case n < 10:
		return "small"
	case n < 100: // reached only if n >= 10
		return "medium"
	default:
		return "large"
	}
}

func switches() {
	fmt.Println("\n== 5. switch ==")
	fmt.Println(kind("Sun"), "|", kind("Fri"), "|", kind("Mon"))
	fmt.Println(size(7), size(70), size(700))
}

func labels() {
	fmt.Println("\n== 6. break with a label ==")
	grid := [][]int{{3, 8, 1}, {5, 0, 7}, {2, 9, 4}}
	checked := 0
search:
	for r, row := range grid {
		for c, v := range row {
			checked++
			if v == 0 {
				fmt.Printf("found 0 in row %d, column %d\n", r, c)
				break search // leaves both loops
			}
		}
	}
	fmt.Println("checked", checked, "of 9")
}

func divide(a, b int) (int, int, error) {
	if b == 0 {
		return 0, 0, fmt.Errorf("can't divide %d by 0", a)
	}
	return a / b, a % b, nil
}

// bounds shows named results: the names tell the reader which number is which.
func bounds(nums []int) (lowest, highest int) {
	lowest, highest = nums[0], nums[0]
	for _, n := range nums {
		lowest = min(lowest, n)
		highest = max(highest, n)
	}
	return lowest, highest
}

func results() {
	fmt.Println("\n== 7. several results ==")
	q, r, err := divide(17, 5)
	fmt.Println(q, r, err)
	_, _, err = divide(17, 0)
	fmt.Println(err)
	lowest, highest := bounds([]int{4, 9, 2})
	fmt.Println(lowest, highest)
}

func total(label string, nums ...int) string {
	sum := 0
	for _, n := range nums { // nums is a slice
		sum += n
	}
	return fmt.Sprintf("%s: %d values, sum %d", label, len(nums), sum)
}

func variadics() {
	fmt.Println("\n== 8. any number of arguments ==")
	fmt.Println(total("none"))
	fmt.Println(total("three", 1, 2, 3))
	scores := []int{10, 20}
	fmt.Println(total("slice", scores...)) // hand over a slice
}

func apply(nums []int, f func(int) int) []int {
	out := make([]int, 0, len(nums))
	for _, n := range nums {
		out = append(out, f(n))
	}
	return out
}

func square(n int) int { return n * n }

func functionValues() {
	fmt.Println("\n== 9. functions are values ==")
	fmt.Println(apply([]int{1, 2, 3}, square))
	offset := 100
	fmt.Println(apply([]int{1, 2, 3}, func(n int) int { return n + offset }))

	words := []string{"pear", "fig", "banana"}
	slices.SortFunc(words, func(a, b string) int { return len(a) - len(b) })
	fmt.Println(strings.Join(words, " "))
}

func defers() {
	fmt.Println("\n== 10. defer ==")
	visit("report.txt")
	fmt.Println("back in the caller")
}

func visit(name string) {
	fmt.Println("open ", name)
	defer fmt.Println("close", name) // runs when visit returns
	defer fmt.Println("flush", name)
	if strings.HasSuffix(name, ".txt") {
		fmt.Println("read ", name)
		return // both deferred calls still run
	}
	fmt.Println("skip ", name)
}
