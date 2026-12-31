// Package a08 holds the solutions for "Go for data and AI".
package a08

import (
	"cmp"
	"context"
	"math"
	"slices"
)

func Normalize(v []float32) []float32 {
	var sum float64
	for _, x := range v {
		sum += float64(x) * float64(x)
	}
	if sum == 0 {
		return nil
	}
	length := math.Sqrt(sum)
	out := make([]float32, len(v))
	for i, x := range v {
		out[i] = float32(float64(x) / length)
	}
	return out
}

func Chunks(text string, size, overlap int) []string {
	if text == "" || overlap < 0 || size <= overlap {
		return nil
	}
	runes := []rune(text)
	var out []string
	for start := 0; ; start += size - overlap {
		end := min(start+size, len(runes))
		out = append(out, string(runes[start:end]))
		if end == len(runes) {
			return out
		}
	}
}

func Quantize(v []float32) (codes []int8, scale float32) {
	var largest float64
	for _, x := range v {
		largest = max(largest, math.Abs(float64(x)))
	}
	codes = make([]int8, len(v))
	if largest == 0 {
		return codes, 0
	}
	for i, x := range v {
		codes[i] = int8(math.Round(float64(x) / largest * 127))
	}
	return codes, float32(largest / 127)
}

func DotInt8(a, b []int8) int32 {
	var sum int32
	for i, x := range a {
		sum += int32(x) * int32(b[i]) // convert first, then multiply
	}
	return sum
}

type Hit struct {
	ID    string
	Score float32
}

type Shard func(ctx context.Context, query []float32, k int) ([]Hit, error)

func Gather(ctx context.Context, shards []Shard, query []float32, k int) (hits []Hit, missing int) {
	type answer struct {
		hits []Hit
		err  error
	}
	answers := make(chan answer, len(shards)) // room for everybody, so a late shard can still send
	for _, shard := range shards {
		go func() {
			found, err := shard(ctx, query, k)
			answers <- answer{found, err}
		}()
	}

	missing = len(shards)
wait:
	for range shards {
		select {
		case a := <-answers:
			if a.err == nil {
				missing--
				hits = append(hits, a.hits...)
			}
		case <-ctx.Done():
			break wait
		}
	}
	slices.SortFunc(hits, func(a, b Hit) int {
		return cmp.Or(cmp.Compare(b.Score, a.Score), cmp.Compare(a.ID, b.ID))
	})
	return hits[:min(k, len(hits))], missing
}
