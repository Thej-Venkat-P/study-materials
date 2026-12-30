package main

import (
	"math/rand/v2"
	"testing"
)

// words returns 10,000 random words of 3 to 10 letters.
func words() []string {
	r := rand.New(rand.NewPCG(1, 2))
	out := make([]string, 10_000)
	for i := range out {
		w := make([]byte, 3+r.IntN(8))
		for j := range w {
			w[j] = 'a' + byte(r.IntN(26))
		}
		out[i] = string(w)
	}
	return out
}

func BenchmarkBuildTrieArray(b *testing.B) {
	ws := words()
	for b.Loop() {
		t := &Trie{}
		for _, w := range ws {
			t.Insert(w)
		}
	}
}

func BenchmarkBuildTrieMap(b *testing.B) {
	ws := words()
	for b.Loop() {
		t := &MapTrie{}
		for _, w := range ws {
			t.Insert(w)
		}
	}
}

func BenchmarkBuildSet(b *testing.B) {
	ws := words()
	for b.Loop() {
		set := map[string]bool{}
		for _, w := range ws {
			set[w] = true
		}
	}
}

func BenchmarkFindTrieArray(b *testing.B) {
	ws := words()
	t := &Trie{}
	for _, w := range ws {
		t.Insert(w)
	}
	for b.Loop() {
		for _, w := range ws {
			if n := t.find(w); n == nil || !n.word {
				b.Fatal(w)
			}
		}
	}
}

func BenchmarkFindSet(b *testing.B) {
	ws := words()
	set := map[string]bool{}
	for _, w := range ws {
		set[w] = true
	}
	for b.Loop() {
		for _, w := range ws {
			if !set[w] {
				b.Fatal(w)
			}
		}
	}
}
