// Package dsa24 holds the Go templates of the DSA lesson "String algorithms".
//
// Lesson: 08-dsa/24_string_algorithms.ipynb, section "In Go". Run: go test ./solutions/dsa_24...
package dsa24

// prefixFunction returns KMP's table: pi[i] is the length of the longest border of s[:i+1].
// A border is a proper prefix that is also a suffix.
func prefixFunction(s string) []int {
	pi := make([]int, len(s))
	j := 0 // length of the border that we try to extend
	for i := 1; i < len(s); i++ {
		for j > 0 && s[i] != s[j] {
			j = pi[j-1] // fall back to the next shorter border
		}
		if s[i] == s[j] {
			j++
		}
		pi[i] = j
	}
	return pi
}

// LeetCode 28, Find the Index of the First Occurrence in a String: KMP never goes back in the text.
func strStr(haystack string, needle string) int {
	if needle == "" {
		return 0
	}
	pi := prefixFunction(needle)
	j := 0 // how many bytes of needle match right now
	for i := range len(haystack) {
		for j > 0 && haystack[i] != needle[j] {
			j = pi[j-1]
		}
		if haystack[i] == needle[j] {
			j++
		}
		if j == len(needle) {
			return i + 1 - j
		}
	}
	return -1
}

// LeetCode 459, Repeated Substring Pattern: the smallest period divides the length.
func repeatedSubstringPattern(s string) bool {
	if s == "" {
		return false
	}
	border := prefixFunction(s)[len(s)-1]
	return border > 0 && len(s)%(len(s)-border) == 0
}

// LeetCode 187, Repeated DNA Sequences: the last ten letters as a rolling 20-bit number.
func findRepeatedDnaSequences(s string) []string {
	const mask = 1<<20 - 1
	code := [256]int{'A': 0, 'C': 1, 'G': 2, 'T': 3}
	seen := map[int]int{}
	var out []string
	window := 0
	for i := range len(s) {
		window = (window<<2 | code[s[i]]) & mask // the oldest letter falls off the top
		if i >= 9 {
			seen[window]++
			if seen[window] == 2 { // report it once
				out = append(out, s[i-9:i+1])
			}
		}
	}
	return out
}

// rabinKarp returns the first place of pattern in text, or -1. It compares rolling hashes
// first. base should be random and below the modulus.
func rabinKarp(text, pattern string, base uint64) int {
	const m = 1_000_000_007 // the products stay below 2^64
	k := len(pattern)
	if k > len(text) {
		return -1
	}
	top := uint64(1) // base^(k-1), the weight of the oldest byte
	for range k - 1 {
		top = top * base % m
	}
	var target, h uint64
	for i := range k {
		target = (target*base + uint64(pattern[i])) % m
		h = (h*base + uint64(text[i])) % m
	}
	for start := 0; ; start++ {
		if h == target && text[start:start+k] == pattern {
			return start // equal hashes are only a hint: compare the bytes as well
		}
		if start+k == len(text) {
			return -1
		}
		oldest := uint64(text[start]) * top % m             // k > 0: an empty pattern returned at start 0
		h = ((h+m-oldest)*base + uint64(text[start+k])) % m // +m: never below zero
	}
}
