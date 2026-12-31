package main

import (
	"hash/fnv"
	"strings"
	"unicode"
)

const dim = 256

// Embed turns a text into a vector without any model: it counts groups of three letters.
// Texts that share many groups get similar vectors. It knows letters, not meanings.
func Embed(text string) []float32 {
	vec := make([]float32, dim)
	words := strings.FieldsFunc(strings.ToLower(text), func(r rune) bool { return !unicode.IsLetter(r) })
	for _, word := range words {
		letters := []rune(" " + word + " ")
		for i := range len(letters) - 2 {
			h := fnv.New32a()
			h.Write([]byte(string(letters[i : i+3])))
			vec[h.Sum32()%dim]++
		}
	}
	return vec
}
