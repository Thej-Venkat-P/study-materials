package main

import (
	"math/rand/v2"
	"strconv"
)

// randomIndex returns an index with n vectors, the same ones in every run.
func randomIndex(n, dim int) *Index {
	r := rand.New(rand.NewPCG(1, 2))
	x := NewIndex(dim)
	x.data = make([]float32, 0, n*dim)
	vec := make([]float32, dim)
	for i := range n {
		for j := range vec {
			vec[j] = float32(r.NormFloat64())
		}
		if err := x.Add("v"+strconv.Itoa(i), vec); err != nil {
			panic(err) // can't happen: the length fits, and the numbers aren't all 0
		}
	}
	return x
}
