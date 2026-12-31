package main

import (
	"slices"
	"sync"
)

// Request asks for the word that is closest to Query. The JSON names are the contract with Python.
type Request struct {
	Query   string   `json:"query"`
	Words   []string `json:"words"`
	Workers int      `json:"workers"` // how many goroutines; 0 means 1
}

// Match is the answer.
type Match struct {
	Word     string `json:"word"`
	Distance int    `json:"distance"`
}

// Distance counts the edits (insert, delete or replace one letter) that turn a into b.
func Distance(a, b string) int {
	x, y := []rune(a), []rune(b)
	row := make([]int, len(y)+1)
	for j := range row {
		row[j] = j
	}
	for i, r := range x {
		diagonal := row[0]
		row[0] = i + 1
		for j, s := range y {
			cost := diagonal
			if r != s {
				cost = 1 + min(diagonal, row[j], row[j+1])
			}
			diagonal, row[j+1] = row[j+1], cost
		}
	}
	return row[len(y)]
}

// Closest compares the query with all words. The first of several equally good words wins.
func Closest(req Request) Match {
	if len(req.Words) == 0 {
		return Match{Distance: -1}
	}
	size := (len(req.Words) + max(req.Workers, 1) - 1) / max(req.Workers, 1)
	parts := slices.Collect(slices.Chunk(req.Words, size))
	best := make([]Match, len(parts)) // one place per goroutine, so no lock is needed
	var wg sync.WaitGroup
	for i, words := range parts {
		wg.Go(func() { best[i] = closestOf(req.Query, words) })
	}
	wg.Wait()
	return slices.MinFunc(best, func(a, b Match) int { return a.Distance - b.Distance })
}

func closestOf(query string, words []string) Match {
	best := Match{words[0], Distance(query, words[0])}
	for _, w := range words[1:] {
		if d := Distance(query, w); d < best.Distance {
			best = Match{w, d}
		}
	}
	return best
}
