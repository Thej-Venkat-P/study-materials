package dsa24

import (
	"math/rand/v2"
	"slices"
	"strings"
	"testing"
)

func TestPrefixFunction(t *testing.T) {
	tests := map[string][]int{
		"ababaca": {0, 0, 1, 2, 3, 0, 1},
		"aaaa":    {0, 1, 2, 3},
		"abcd":    {0, 0, 0, 0},
		"":        nil,
	}
	for s, want := range tests {
		if got := prefixFunction(s); !slices.Equal(got, want) {
			t.Errorf("prefixFunction(%q) = %v, want %v", s, got, want)
		}
	}
}

func TestSearch(t *testing.T) {
	tests := []struct {
		text, pattern string
		want          int
	}{
		{"sadbutsad", "sad", 0},
		{"leetcode", "leeto", -1},
		{"ababcabababaca", "ababaca", 7},
		{"a", "aa", -1},
		{"abc", "", 0},
		{"", "", 0},
		{"zzz", "z", 0},
		{"cbaabc", "abc", 3},
	}
	for _, tc := range tests {
		if got := strStr(tc.text, tc.pattern); got != tc.want {
			t.Errorf("strStr(%q, %q) = %d, want %d", tc.text, tc.pattern, got, tc.want)
		}
		for _, base := range []uint64{911_382_323, 1} { // base 1: all anagrams collide
			if got := rabinKarp(tc.text, tc.pattern, base); got != tc.want {
				t.Errorf("rabinKarp(%q, %q, %d) = %d, want %d", tc.text, tc.pattern, base, got, tc.want)
			}
		}
	}
}

func TestRepeatedSubstringPattern(t *testing.T) {
	tests := map[string]bool{"abab": true, "aba": false, "abcabcabcabc": true, "a": false, "aaaa": true, "": false}
	for s, want := range tests {
		if got := repeatedSubstringPattern(s); got != want {
			t.Errorf("repeatedSubstringPattern(%q) = %v, want %v", s, got, want)
		}
	}
}

func TestFindRepeatedDnaSequences(t *testing.T) {
	tests := map[string][]string{
		"AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT": {"AAAAACCCCC", "CCCCCAAAAA"},
		"AAAAAAAAAAAAA":                    {"AAAAAAAAAA"},
		"ACGT":                             nil,
		"":                                 nil,
	}
	for s, want := range tests {
		if got := findRepeatedDnaSequences(s); !slices.Equal(got, want) {
			t.Errorf("findRepeatedDnaSequences(%q) = %q, want %q", s, got, want)
		}
	}
}

// strings.Index is the version that we can trust.
func TestSearchRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	word := func(n int) string {
		b := make([]byte, n)
		for i := range b {
			b[i] = "ab"[rng.IntN(2)]
		}
		return string(b)
	}
	for range 2000 {
		text, pattern := word(rng.IntN(20)), word(rng.IntN(6))
		want := strings.Index(text, pattern)
		if got := strStr(text, pattern); got != want {
			t.Fatalf("strStr(%q, %q) = %d, want %d", text, pattern, got, want)
		}
		if got := rabinKarp(text, pattern, 1+rng.Uint64N(1_000_000_006)); got != want {
			t.Fatalf("rabinKarp(%q, %q) = %d, want %d", text, pattern, got, want)
		}
	}
}
