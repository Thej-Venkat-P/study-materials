// Package a08 holds the exercises for "Go for data and AI".
// Solve the places marked with TODO, then run
//
//	go test ./exercises/a08...
//
// No exercise needs a model or a network.
package a08

import "context"

// Normalize returns a new vector with the same direction as v and length 1.
// It doesn't change v. If the length is 0, it returns nil.
// It must also work for numbers whose squares are too big, or too small, for a float32.
func Normalize(v []float32) []float32 {
	return nil // TODO: exercise 1
}

// Chunks cuts a text into pieces of at most size characters (runes). Each piece starts with the
// last overlap characters of the piece before it. The last piece ends with the text, and no piece
// lies completely inside the one before it. It returns nil for an empty text, or if size and
// overlap make no sense together.
func Chunks(text string, size, overlap int) []string {
	return nil // TODO: exercise 2
}

// Quantize stores v in a quarter of the memory: v[i] is about float32(codes[i]) * scale.
// The number with the largest absolute value becomes 127 or -127.
// If all numbers are 0, all codes and the scale are 0.
func Quantize(v []float32) (codes []int8, scale float32) {
	return nil, 0 // TODO: exercise 3
}

// DotInt8 multiplies the codes in pairs and adds up the products.
func DotInt8(a, b []int8) int32 {
	return 0 // TODO: exercise 3
}

// Hit is one search result. A higher score means more similar.
type Hit struct {
	ID    string
	Score float32
}

// Shard searches in one part of a large collection and returns its k best hits, best first.
// It should stop when ctx ends, but not every shard does.
type Shard func(ctx context.Context, query []float32, k int) ([]Hit, error)

// Gather asks all shards at the same time and returns the k best hits of all of them.
//   - Higher scores come first. Hits with the same score are ordered by ID.
//   - missing counts the shards that failed or didn't answer before ctx ended.
//     Gather uses the other answers and doesn't wait any longer.
//   - A shard that answers too late must not block forever.
func Gather(ctx context.Context, shards []Shard, query []float32, k int) (hits []Hit, missing int) {
	return nil, 0 // TODO: exercise 4
}
