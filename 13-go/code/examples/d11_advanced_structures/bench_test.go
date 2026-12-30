package main

import (
	"math/rand/v2"
	"testing"
)

// text returns n random letters a to d.
func text(seed uint64, n int) string {
	r := rand.New(rand.NewPCG(seed, 0))
	b := make([]byte, n)
	for i := range b {
		b[i] = 'a' + byte(r.IntN(4))
	}
	return string(b)
}

// The longest common subsequence of two texts with 1,000 letters each.

func benchmarkLCS(b *testing.B, lcs func(a, b string) int) {
	x, y := text(1, 1000), text(2, 1000)
	want := lcsRows(x, y)
	for b.Loop() {
		if got := lcs(x, y); got != want {
			b.Fatal(got, want)
		}
	}
}

func BenchmarkLCSMemo(b *testing.B)  { benchmarkLCS(b, lcsMemo) }
func BenchmarkLCSTable(b *testing.B) { benchmarkLCS(b, lcsTable) }
func BenchmarkLCSRows(b *testing.B)  { benchmarkLCS(b, lcsRows) }
