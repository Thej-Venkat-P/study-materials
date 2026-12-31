package main

import (
	"cmp"
	"errors"
	"fmt"
	"math"
	"slices"
	"sync"
)

// Hit is one search result. A higher score means more similar.
type Hit struct {
	ID    string
	Score float32
}

// Index finds the nearest vectors by comparing the query with all of them.
type Index struct {
	dim  int
	ids  []string
	data []float32 // all vectors in one block: vector i is data[i*dim : (i+1)*dim]
}

func NewIndex(dim int) *Index { return &Index{dim: dim} }

// Len returns the number of stored vectors.
func (x *Index) Len() int { return len(x.ids) }

// Add stores a copy of vec, scaled to length 1.
func (x *Index) Add(id string, vec []float32) error {
	if len(vec) != x.dim {
		return fmt.Errorf("add %q: got %d numbers, want %d", id, len(vec), x.dim)
	}
	length := math.Sqrt(float64(Dot(vec, vec)))
	if length == 0 {
		return fmt.Errorf("add %q: %w", id, errZero)
	}
	for _, v := range vec {
		x.data = append(x.data, float32(float64(v)/length))
	}
	x.ids = append(x.ids, id)
	return nil
}

var errZero = errors.New("the vector has length 0")

// Search returns the k most similar vectors, best first. The query must have length 1.
func (x *Index) Search(query []float32, k int) []Hit {
	return x.scan(query, k, 0, x.Len()).hits
}

// SearchParallel gives the same answer as Search and splits the work between several goroutines.
func (x *Index) SearchParallel(query []float32, k, workers int) []Hit {
	parts := make([]top, workers)
	var wg sync.WaitGroup
	for w := range workers {
		wg.Go(func() {
			from, to := w*x.Len()/workers, (w+1)*x.Len()/workers
			parts[w] = x.scan(query, k, from, to) // each goroutine writes only its own part
		})
	}
	wg.Wait()

	best := top{k: k}
	for _, part := range parts {
		for _, h := range part.hits {
			best.add(h)
		}
	}
	return best.hits
}

// scan compares the query with the vectors from:to.
func (x *Index) scan(query []float32, k, from, to int) top {
	best := top{k: k}
	for i := from; i < to; i++ {
		score := Dot4(query, x.data[i*x.dim:(i+1)*x.dim])
		best.add(Hit{x.ids[i], score})
	}
	return best
}

// top keeps the k best hits, best first.
type top struct {
	k    int
	hits []Hit
}

func (t *top) add(h Hit) {
	full := len(t.hits) >= t.k
	if full && (t.k <= 0 || compare(h, t.hits[t.k-1]) >= 0) {
		return // the usual case: not better than the worst of the best
	}
	if full {
		t.hits = t.hits[:t.k-1]
	}
	at, _ := slices.BinarySearchFunc(t.hits, h, compare)
	t.hits = slices.Insert(t.hits, at, h)
}

// compare puts the higher score first. Equal scores are ordered by ID, so that every run gives the same list.
func compare(a, b Hit) int {
	return cmp.Or(cmp.Compare(b.Score, a.Score), cmp.Compare(a.ID, b.ID))
}
