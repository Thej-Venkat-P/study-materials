package main

import (
	"slices"
	"strings"
	"testing"
)

// go test -bench Key -benchmem ./examples/d04...
func BenchmarkKey(b *testing.B) {
	words := []string{"listen", "silent", "granite", "tearing", "ingrate", "stone", "notes", "onset"}
	b.Run("array of 26 int", func(b *testing.B) {
		groups := map[[26]int]int{}
		for b.Loop() {
			for _, w := range words {
				groups[countLetters(w)]++
			}
		}
	})
	b.Run("sorted letters", func(b *testing.B) {
		groups := map[string]int{}
		for b.Loop() {
			for _, w := range words {
				letters := []byte(w)
				slices.Sort(letters)
				groups[string(letters)]++
			}
		}
	})
}

// go test -bench Count -benchmem ./examples/d04...
func BenchmarkCount(b *testing.B) {
	text := strings.Repeat("thequickbrownfoxjumpsoverthelazydog", 1_000)
	b.Run("array", func(b *testing.B) {
		for b.Loop() {
			_ = countLetters(text)
		}
	})
	b.Run("map", func(b *testing.B) {
		for b.Loop() {
			counts := map[rune]int{}
			for _, r := range text {
				counts[r]++
			}
		}
	})
}

// go test -bench Substring -benchmem ./examples/d04...
func BenchmarkSubstring(b *testing.B) {
	text := strings.Repeat("ACGTTGCA", 1_000)
	const k = 100
	b.Run("s[i:j]", func(b *testing.B) {
		for b.Loop() {
			n := 0
			for i := 0; i+k <= len(text); i++ {
				n += len(text[i : i+k])
			}
			_ = n
		}
	})
	b.Run("strings.Clone", func(b *testing.B) {
		for b.Loop() {
			n := 0
			for i := 0; i+k <= len(text); i++ {
				n += len(strings.Clone(text[i : i+k]))
			}
			_ = n
		}
	})
}
