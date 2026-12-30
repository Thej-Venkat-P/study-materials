// Closures and iterators: a runnable tour of the lesson.
//
//	go run ./examples/i02...
package main

import (
	"fmt"
	"iter"
	"maps"
	"slices"
	"strings"
)

func main() {
	closures()
	memoise()
	wrappers()
	firstIterator()
	yieldFalse()
	twoValues()
	library()
	lazyChain()
	pull()
	cleanUp()
}

// newCounter returns a function with its own private variable.
func newCounter() func() int {
	n := 0
	return func() int {
		n++
		return n
	}
}

func closures() {
	fmt.Println("== 1. a closure keeps its variables ==")
	a, b := newCounter(), newCounter()
	fmt.Println(a(), a(), a(), b())

	price := 10
	show := func() { fmt.Println("price is", price) }
	price = 12 // show sees the variable, not a copy of the 10
	show()
}

// Memo returns a version of f that computes every result only once.
func Memo[K comparable, V any](f func(K) V) func(K) V {
	known := map[K]V{}
	return func(k K) V {
		if v, ok := known[k]; ok {
			return v
		}
		v := f(k)
		known[k] = v
		return v
	}
}

func memoise() {
	fmt.Println("\n== 2. memoise ==")
	calls := 0
	var fib func(int) int // declared first, so that the function can call itself
	fib = Memo(func(n int) int {
		calls++
		if n < 2 {
			return n
		}
		return fib(n-1) + fib(n-2)
	})
	fmt.Println(fib(80), "after", calls, "calls")
}

// Greeter is the kind of function that we wrap.
type Greeter func(name string) string

// Loud returns a Greeter that calls g and changes the result.
func Loud(g Greeter) Greeter {
	return func(name string) string {
		return strings.ToUpper(g(name)) + "!"
	}
}

// Logged writes a line to log before and after every call of g.
func Logged(log *[]string, g Greeter) Greeter {
	return func(name string) string {
		*log = append(*log, "start "+name)
		defer func() { *log = append(*log, "end "+name) }()
		return g(name)
	}
}

func hello(name string) string { return "hello " + name }

func wrappers() {
	fmt.Println("\n== 3. wrappers ==")
	var log []string
	greet := Logged(&log, Loud(hello))
	fmt.Println(greet("Ada"))
	fmt.Printf("%q\n", log)
}

// Countdown hands out n, n-1, …, 1.
func Countdown(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := n; i > 0; i-- {
			if !yield(i) {
				return
			}
		}
	}
}

func firstIterator() {
	fmt.Println("\n== 4. range over a function ==")
	seq := Countdown(3)
	for v := range seq {
		fmt.Print(v, " ")
	}
	for v := range seq { // starts again from 3
		fmt.Print(v, " ")
	}
	fmt.Println()

	// The same without range: the loop body is a function.
	seq(func(v int) bool {
		fmt.Print(v, " ")
		return true
	})
	fmt.Println()
}

// Traced hands out 1, 2, 3, … and tells what yield answers.
func Traced() iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 1; ; i++ {
			more := yield(i)
			fmt.Printf("  yield(%d) returned %t\n", i, more)
			if !more {
				return
			}
		}
	}
}

func yieldFalse() {
	fmt.Println("\n== 5. how break reaches the iterator ==")
	for v := range Traced() {
		fmt.Println("body gets", v)
		if v == 2 {
			break
		}
	}
	fmt.Println("after the loop")
}

// Playlist hides how it stores its songs.
type Playlist struct {
	songs []string
}

// All hands out position and title of every song.
func (p *Playlist) All() iter.Seq2[int, string] {
	return func(yield func(int, string) bool) {
		for i, song := range p.songs {
			if !yield(i+1, song) {
				return
			}
		}
	}
}

func twoValues() {
	fmt.Println("\n== 6. two values, and a method All ==")
	p := &Playlist{songs: []string{"Intro", "Blue", "Outro"}}
	for i, song := range p.All() {
		fmt.Printf("%d. %s\n", i, song)
	}
}

func library() {
	fmt.Println("\n== 7. iterators in the standard library ==")
	stock := map[string]int{"tea": 4, "milk": 2, "fig": 9}
	fmt.Println(slices.Sorted(maps.Keys(stock)))
	fmt.Println(slices.Collect(Countdown(4)))

	for i, v := range slices.Backward([]string{"a", "b", "c"}) {
		fmt.Print(i, v, " ")
	}
	fmt.Println()
	for part := range strings.SplitSeq("a,b,c", ",") { // no slice is built
		fmt.Print(part, ";")
	}
	fmt.Println()
	copied := maps.Collect(maps.All(stock))
	fmt.Println(len(copied), copied["fig"])
}

// Naturals hands out 1, 2, 3, … and never ends by itself.
func Naturals() iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 1; yield(i); i++ {
		}
	}
}

// Filter hands on the values for which ok says yes.
func Filter[T any](seq iter.Seq[T], ok func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range seq {
			if ok(v) && !yield(v) {
				return
			}
		}
	}
}

// Map hands on f(v) for every value.
func Map[T, R any](seq iter.Seq[T], f func(T) R) iter.Seq[R] {
	return func(yield func(R) bool) {
		for v := range seq {
			if !yield(f(v)) {
				return
			}
		}
	}
}

// Take hands on the first n values.
func Take[T any](seq iter.Seq[T], n int) iter.Seq[T] {
	return func(yield func(T) bool) {
		if n <= 0 {
			return
		}
		left := n
		for v := range seq {
			left--
			if !yield(v) || left == 0 {
				return
			}
		}
	}
}

func lazyChain() {
	fmt.Println("\n== 8. a lazy chain ==")
	tested := 0
	even := Filter(Naturals(), func(n int) bool { tested++; return n%2 == 0 })
	squares := Map(even, func(n int) int { return n * n })
	firstThree := Take(squares, 3)
	fmt.Println("tested so far:", tested)
	fmt.Println(slices.Collect(firstThree))
	fmt.Println("tested so far:", tested)
}

// Zip hands out pairs until one of the sequences ends.
func Zip[A, B any](as iter.Seq[A], bs iter.Seq[B]) iter.Seq2[A, B] {
	return func(yield func(A, B) bool) {
		next, stop := iter.Pull(bs)
		defer stop()
		for a := range as {
			b, ok := next()
			if !ok || !yield(a, b) {
				return
			}
		}
	}
}

func pull() {
	fmt.Println("\n== 9. iter.Pull ==")
	next, stop := iter.Pull(Countdown(2))
	defer stop()
	fmt.Println(next())
	fmt.Println(next())
	fmt.Println(next())

	for n, word := range Zip(Naturals(), slices.Values([]string{"one", "two"})) {
		fmt.Print(n, "=", word, " ")
	}
	fmt.Println()
}

// Rows pretends to read from a source that must be closed.
func Rows(n int) iter.Seq2[string, error] {
	return func(yield func(string, error) bool) {
		fmt.Println("  open")
		defer fmt.Println("  close")
		for i := 1; ; i++ {
			if i > n {
				yield("", fmt.Errorf("row %d: connection lost", i))
				return
			}
			if !yield(fmt.Sprintf("row %d", i), nil) {
				return
			}
		}
	}
}

func cleanUp() {
	fmt.Println("\n== 10. cleaning up, and errors ==")
	for row := range Rows(5) {
		fmt.Println(row)
		break
	}
	for row, err := range Rows(1) {
		if err != nil {
			fmt.Println("error:", err)
			break
		}
		fmt.Println(row)
	}
}
