// Goroutines and channels: a runnable tour of the lesson.
//
//	go run ./examples/i03...
package main

import (
	"cmp"
	"fmt"
	"slices"
	"strconv"
	"sync"
)

func main() {
	start()
	unbuffered()
	buffered()
	closing()
	directions()
	manySenders()
	mistakes()
	withErrors()
	many()
}

func start() {
	fmt.Println("== 1. go and WaitGroup ==")
	squares := make([]int, 5)
	var wg sync.WaitGroup
	for i := range squares {
		wg.Go(func() { squares[i] = i * i }) // every goroutine has its own place
	}
	wg.Wait() // blocks until all five have returned
	fmt.Println(squares)
}

func unbuffered() {
	fmt.Println("\n== 2. an unbuffered channel ==")
	ch := make(chan string)
	go func() {
		ch <- "first" // waits until somebody receives
		ch <- "second"
	}()
	fmt.Println(<-ch) // waits until somebody sends
	fmt.Println(<-ch)
}

func buffered() {
	fmt.Println("\n== 3. a buffered channel ==")
	ch := make(chan int, 3)
	ch <- 10 // nobody receives yet, but there's room
	ch <- 20
	fmt.Println("len", len(ch), "cap", cap(ch))
	fmt.Println(<-ch, <-ch)
	fmt.Println("len", len(ch), "cap", cap(ch))
}

func closing() {
	fmt.Println("\n== 4. closing ==")
	ch := make(chan int, 3)
	ch <- 7
	ch <- 0
	close(ch) // no more values will come

	v, ok := <-ch
	fmt.Println(v, ok)
	v, ok = <-ch
	fmt.Println(v, ok) // a real 0
	v, ok = <-ch
	fmt.Println(v, ok) // closed and empty
}

// Count sends 1 to n on a new channel and closes it.
func Count(n int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for i := 1; i <= n; i++ {
			out <- i
		}
	}()
	return out
}

// Add receives until in is closed.
func Add(in <-chan int) int {
	total := 0
	for v := range in {
		total += v
	}
	return total
}

func directions() {
	fmt.Println("\n== 5. range and directions ==")
	for v := range Count(3) {
		fmt.Print(v, " ")
	}
	fmt.Println()
	fmt.Println(Add(Count(100)))
}

type size struct {
	word string
	n    int
}

func manySenders() {
	fmt.Println("\n== 6. many senders, one channel ==")
	words := []string{"goroutine", "channel", "go"}
	ch := make(chan size)
	var wg sync.WaitGroup
	for _, w := range words {
		wg.Go(func() { ch <- size{w, len(w)} })
	}
	go func() { // waits next to the loop below
		wg.Wait()
		close(ch)
	}()

	var sizes []size
	for s := range ch { // the order changes from run to run
		sizes = append(sizes, s)
	}
	slices.SortFunc(sizes, func(a, b size) int { return cmp.Compare(a.word, b.word) })
	fmt.Println(sizes)
}

// try runs f and prints its panic.
func try(what string, f func()) {
	defer func() { fmt.Printf("%s: %v\n", what, recover()) }()
	f()
}

func mistakes() {
	fmt.Println("\n== 7. three panics ==")
	ch := make(chan int, 1)
	close(ch)
	try("send", func() { ch <- 1 })
	try("close again", func() { close(ch) })
	var none chan int
	try("close nil", func() { close(none) })
}

type parsed struct {
	n   int
	err error
}

// parse converts text in a goroutine and sends exactly one result.
func parse(text string) <-chan parsed {
	out := make(chan parsed, 1) // room for the result, so the goroutine can always finish
	go func() {
		n, err := strconv.Atoi(text)
		out <- parsed{n, err}
	}()
	return out
}

func withErrors() {
	fmt.Println("\n== 8. errors come back through the channel ==")
	a, b := parse("42"), parse("4x2") // both run at the same time
	for _, ch := range []<-chan parsed{a, b} {
		if r := <-ch; r.err != nil {
			fmt.Println("error:", r.err)
		} else {
			fmt.Println("number:", r.n)
		}
	}
}

func many() {
	fmt.Println("\n== 9. a hundred thousand goroutines ==")
	const n = 100_000
	ch := make(chan int)
	for i := range n {
		go func() { ch <- i }()
	}
	total := 0
	for range n {
		total += <-ch
	}
	fmt.Println(total)
}
