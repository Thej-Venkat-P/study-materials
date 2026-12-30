// Select, context and concurrency patterns: a runnable tour of the lesson.
//
//	go run ./examples/i04...
package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"runtime/pprof"
	"strings"
	"sync"
	"time"

	"golang.org/x/sync/errgroup"
)

func main() {
	selecting()
	withDefault()
	timeouts()
	nilChannels()
	cancelling()
	deadlines()
	values()
	workerPool()
	pipeline()
	withErrgroup()
	leaks()
}

func selecting() {
	fmt.Println("== 1. select ==")
	tea, coffee := make(chan string), make(chan string)
	go func() { coffee <- "coffee is ready" }()
	select {
	case msg := <-tea:
		fmt.Println(msg)
	case msg := <-coffee:
		fmt.Println(msg)
	}

	left, right := make(chan int), make(chan int)
	close(left) // a closed channel is always ready
	close(right)
	var fromLeft, fromRight int
	for range 1000 {
		select {
		case <-left:
			fromLeft++
		case <-right:
			fromRight++
		}
	}
	fmt.Println("both were chosen:", fromLeft > 0 && fromRight > 0)
}

func withDefault() {
	fmt.Println("\n== 2. default ==")
	ch := make(chan int, 2)
	for i := range 4 {
		select {
		case ch <- i:
			fmt.Println("sent", i)
		default: // no room right now
			fmt.Println("dropped", i)
		}
	}
}

func timeouts() {
	fmt.Println("\n== 3. a timeout ==")
	answer := make(chan string) // nobody will ever send
	select {
	case text := <-answer:
		fmt.Println(text)
	case <-time.After(20 * time.Millisecond):
		fmt.Println("no answer after 20ms")
	}
}

// count sends 1 to n and closes the channel.
func count(n int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for i := range n {
			out <- i + 1
		}
	}()
	return out
}

func nilChannels() {
	fmt.Println("\n== 4. switch a case off ==")
	a, b := count(10), count(100)
	total := 0
	for a != nil || b != nil {
		select {
		case v, ok := <-a:
			if !ok {
				a = nil // this case is never ready again
				continue
			}
			total += v
		case v, ok := <-b:
			if !ok {
				b = nil
				continue
			}
			total += v
		}
	}
	fmt.Println(total)
}

// Naturals sends 1, 2, 3, … until ctx is cancelled.
func Naturals(ctx context.Context) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for i := 1; ; i++ {
			select {
			case out <- i:
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}

func cancelling() {
	fmt.Println("\n== 5. cancel with a context ==")
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel() // calling it twice does no harm

	numbers := Naturals(ctx)
	fmt.Println(<-numbers, <-numbers, <-numbers)
	cancel()
	for range numbers { // ends when the goroutine has closed the channel
	}
	fmt.Println("the goroutine has ended:", ctx.Err())
}

// work pretends to work for d. It stops early if ctx is cancelled.
func work(ctx context.Context, d time.Duration) error {
	select {
	case <-time.After(d):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

func deadlines() {
	fmt.Println("\n== 6. deadlines, children and causes ==")
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Millisecond)
	defer cancel()
	err := work(ctx, 10*time.Second)
	fmt.Println(err, errors.Is(err, context.DeadlineExceeded))

	parent, stop := context.WithCancelCause(context.Background())
	child, cancelChild := context.WithTimeout(parent, time.Hour)
	defer cancelChild()
	stop(errors.New("the user closed the window"))
	fmt.Println(work(child, 10*time.Second), "|", context.Cause(child))
}

// requestKey is private, so no other package can use the same key.
type requestKey struct{}

// WithRequestID returns a context that carries the ID.
func WithRequestID(ctx context.Context, id string) context.Context {
	return context.WithValue(ctx, requestKey{}, id)
}

// RequestID returns the ID, or "unknown".
func RequestID(ctx context.Context) string {
	if id, ok := ctx.Value(requestKey{}).(string); ok {
		return id
	}
	return "unknown"
}

func values() {
	fmt.Println("\n== 7. values in a context ==")
	ctx := WithRequestID(context.Background(), "r-17")
	fmt.Println(RequestID(ctx), RequestID(context.Background()))
}

// Pool runs f for all jobs, at most workers of them at the same time.
func Pool[T, R any](jobs []T, workers int, f func(T) R) []R {
	results := make([]R, len(jobs))
	next := make(chan int)
	var wg sync.WaitGroup
	for range workers {
		wg.Go(func() {
			for i := range next { // until next is closed
				results[i] = f(jobs[i])
			}
		})
	}
	for i := range jobs {
		next <- i // blocks while all workers are busy
	}
	close(next)
	wg.Wait()
	return results
}

func workerPool() {
	fmt.Println("\n== 8. worker pool ==")
	words := strings.Fields("ten small jobs for only three workers are no problem here")
	fmt.Println(Pool(words, 3, func(w string) int { return len(w) }))
}

// Square receives numbers and sends their squares, until in ends or ctx is cancelled.
func Square(ctx context.Context, in <-chan int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for n := range in {
			select {
			case out <- n * n:
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}

func pipeline() {
	fmt.Println("\n== 9. pipeline ==")
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel() // stops both stages, although we read only a part
	for n := range Square(ctx, Naturals(ctx)) {
		if n > 50 {
			break
		}
		fmt.Print(n, " ")
	}
	fmt.Println()
}

var errNotFound = errors.New("not found")

// size pretends to load a page.
func size(ctx context.Context, page string) (int, error) {
	if page == "missing" {
		return 0, errNotFound
	}
	if err := work(ctx, time.Millisecond); err != nil {
		return 0, err
	}
	return len(page), nil
}

// Sizes loads all pages, two at a time. The first error cancels the rest.
func Sizes(ctx context.Context, pages []string) ([]int, error) {
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(2)
	sizes := make([]int, len(pages))
	for i, page := range pages {
		g.Go(func() error {
			n, err := size(ctx, page)
			if err != nil {
				return fmt.Errorf("page %q: %w", page, err)
			}
			sizes[i] = n
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		return nil, err
	}
	return sizes, nil
}

func withErrgroup() {
	fmt.Println("\n== 10. errgroup ==")
	ctx := context.Background()
	fmt.Println(Sizes(ctx, []string{"home", "about", "news"}))
	fmt.Println(Sizes(ctx, []string{"home", "missing", "about", "news"}))
}

func ask(server string) string { return "answer from " + server }

// fastestWrong returns the first answer. The slower goroutines never end.
func fastestWrong(servers []string) string {
	ch := make(chan string)
	for _, s := range servers {
		go func() { ch <- ask(s) }()
	}
	return <-ch
}

// fastest has room for all answers, so every goroutine can end.
func fastest(servers []string) string {
	ch := make(chan string, len(servers))
	for _, s := range servers {
		go func() { ch <- ask(s) }()
	}
	return <-ch
}

// leaked asks the runtime how many goroutines can never wake up again.
func leaked() int {
	p := pprof.Lookup("goroutineleak") // since Go 1.27
	if err := p.WriteTo(io.Discard, 0); err != nil {
		return -1
	}
	return p.Count()
}

func leaks() {
	fmt.Println("\n== 11. a goroutine leak ==")
	servers := []string{"a", "b", "c"}
	for range 10 {
		fastest(servers)
	}
	fmt.Println("leaked by fastest:", leaked())
	for range 10 {
		fastestWrong(servers)
	}
	for range 1000 { // give the last goroutines time to get stuck
		if leaked() == 20 {
			break
		}
		time.Sleep(time.Millisecond)
	}
	fmt.Println("leaked by fastestWrong:", leaked())
}
