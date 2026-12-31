// The examples of the lesson "Go for data and AI": a small vector search and a batcher, without any model.
//
//	go run ./examples/a08...
//	go test -bench=. ./examples/a08...
//	GOEXPERIMENT=simd go test -bench=. ./examples/a08...
package main

import (
	"context"
	"fmt"
	"math"
	"slices"
	"strings"
	"sync"
	"time"
)

var notes = []struct{ id, text string }{
	{"slices", "Append may copy a slice to a bigger array"},
	{"sorting", "Sort a slice of structs with slices.SortFunc"},
	{"maps", "The order of a map changes from loop to loop"},
	{"channels", "A goroutine that nobody receives from waits forever at its channel"},
	{"context", "Cancel a request with a context and a timeout"},
	{"errors", "Wrap an error with %w and find it with errors.Is"},
	{"tea", "Green tea needs water of eighty degrees"},
}

func main() {
	index := section1()
	section2(index)
	section3(index)
	section4()
}

func section1() *Index {
	fmt.Println("== 1. texts become vectors ==")
	index := NewIndex(dim)
	for _, n := range notes {
		if err := index.Add(n.id, Embed(n.text)); err != nil {
			fmt.Println(err)
		}
	}
	fmt.Println(index.Len(), "notes,", len(index.data), "numbers in one block")
	fmt.Println(index.Add("empty", Embed("123")))
	fmt.Println(index.Add("short", []float32{1, 2, 3}))
	return index
}

func section2(index *Index) {
	fmt.Println("\n== 2. search ==")
	for _, question := range []string{"how to sort structs", "waiting goroutines", "hot drinks"} {
		fmt.Println(question)
		for _, h := range index.Search(unit(Embed(question)), 2) {
			fmt.Printf("  %.2f %s\n", h.Score, h.ID)
		}
	}
}

func section3(index *Index) {
	fmt.Println("\n== 3. several goroutines, the same answer ==")
	big := randomIndex(20_000, 64)
	query := big.data[:64] // the first vector looks for itself
	one := big.Search(query, 3)
	many := big.SearchParallel(query, 3, 8)
	fmt.Println(one[0].ID, one[0].Score > 0.999, len(one))
	fmt.Println("same hits:", slices.Equal(one, many))
	fmt.Println("more goroutines than vectors:", len(index.SearchParallel(unit(Embed("tea")), 3, 50)))
}

// fakeModel needs 20 ms for every call and 1 ms more for every text. It counts its own work.
type fakeModel struct {
	mu    sync.Mutex // one model, one call at a time
	calls int
	busy  time.Duration
}

func (m *fakeModel) embed(texts []string) ([][]float32, error) {
	m.mu.Lock()
	defer m.mu.Unlock()
	cost := 20*time.Millisecond + time.Duration(len(texts))*time.Millisecond
	time.Sleep(cost)
	m.calls++
	m.busy += cost

	vecs := make([][]float32, len(texts))
	for i, text := range texts {
		if strings.TrimSpace(text) == "" {
			return nil, fmt.Errorf("text %d of %d is empty", i+1, len(texts))
		}
		vecs[i] = Embed(text)
	}
	return vecs, nil
}

func section4() {
	fmt.Println("\n== 4. many callers, few model calls ==")
	ctx, stop := context.WithCancel(context.Background())
	defer stop()

	var alone fakeModel
	for i := range 32 {
		alone.embed([]string{fmt.Sprint("question number ", i)})
	}
	fmt.Println("one by one:", alone.calls, "calls,", alone.busy)

	var shared fakeModel
	b := NewBatcher(ctx, shared.embed, 16, 200*time.Millisecond)
	var wg sync.WaitGroup
	for i := range 32 {
		wg.Go(func() {
			text := fmt.Sprint("question number ", i)
			vec, err := b.Embed(ctx, text)
			if err != nil || !slices.Equal(vec, Embed(text)) {
				fmt.Println("wrong answer for", text, err)
			}
		})
	}
	wg.Wait()
	fmt.Println("batched:   ", shared.calls, "calls,", shared.busy)

	late, cancel := context.WithTimeout(ctx, 50*time.Millisecond)
	defer cancel()
	_, err := b.Embed(late, "alone in the batch")
	fmt.Println("a caller with little time:", err)
}

// unit returns a copy of vec with length 1.
func unit(vec []float32) []float32 {
	length := math.Sqrt(float64(Dot(vec, vec)))
	out := make([]float32, len(vec))
	for i, v := range vec {
		out[i] = float32(float64(v) / length)
	}
	return out
}
