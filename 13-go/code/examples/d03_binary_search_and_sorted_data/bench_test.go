package main

import (
	"fmt"
	"math/rand/v2"
	"slices"
	"testing"
)

// go test -bench Build ./examples/d03...
func BenchmarkBuild(b *testing.B) {
	for _, n := range []int{1_000, 10_000, 100_000} {
		values := rand.New(rand.NewPCG(1, 2)).Perm(n)
		b.Run(fmt.Sprintf("insert each in place/n=%d", n), func(b *testing.B) {
			for b.Loop() {
				var s []int
				for _, x := range values {
					i, _ := slices.BinarySearch(s, x)
					s = slices.Insert(s, i, x)
				}
			}
		})
		b.Run(fmt.Sprintf("copy all, sort once/n=%d", n), func(b *testing.B) {
			for b.Loop() {
				s := slices.Clone(values)
				slices.Sort(s)
			}
		})
	}
}
