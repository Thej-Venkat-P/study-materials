// Package b05 holds the reference solutions for "Strings, runes and bytes".
package b05

import (
	"slices"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Reverse returns the characters of s in reverse order.
func Reverse(s string) string {
	r := []rune(s) // whole characters, not bytes
	slices.Reverse(r)
	return string(r)
}

// Initials returns the first character of each word: "AL" for "Ada Lovelace".
func Initials(name string) string {
	var b strings.Builder
	for _, word := range strings.Fields(name) {
		first, _ := utf8.DecodeRuneInString(word)
		b.WriteRune(first)
	}
	return b.String()
}

// SumList adds the numbers in a text such as "3, 4,5". Spaces around a number are fine.
// For anything that isn't a whole number it returns 0 and the error.
func SumList(text string) (int, error) {
	sum := 0
	for _, part := range strings.Split(text, ",") {
		n, err := strconv.Atoi(strings.TrimSpace(part))
		if err != nil {
			return 0, err
		}
		sum += n
	}
	return sum, nil
}

// Shorten returns s if it has at most n characters.
// Otherwise it returns the first n characters, followed by "…".
func Shorten(s string, n int) string {
	count := 0
	for i := range s { // i is the byte position where a character starts
		if count == n {
			return s[:i] + "…"
		}
		count++
	}
	return s
}

// Encode writes each run of equal characters as the character and its count: "aaab" becomes "a3b1".
func Encode(s string) string {
	var b strings.Builder
	var last rune
	count := 0
	flush := func() {
		if count > 0 {
			b.WriteRune(last)
			b.WriteString(strconv.Itoa(count))
		}
	}
	for _, r := range s {
		if count > 0 && r == last {
			count++
			continue
		}
		flush()
		last, count = r, 1
	}
	flush()
	return b.String()
}

// IsPalindrome reports whether s reads the same in both directions.
// It looks only at letters and digits, ignores upper and lower case, and allocates no memory.
func IsPalindrome(s string) bool {
	for len(s) > 0 {
		first, size := utf8.DecodeRuneInString(s)
		if !unicode.IsLetter(first) && !unicode.IsDigit(first) {
			s = s[size:]
			continue
		}
		last, size := utf8.DecodeLastRuneInString(s)
		if !unicode.IsLetter(last) && !unicode.IsDigit(last) {
			s = s[:len(s)-size]
			continue
		}
		if unicode.ToLower(first) != unicode.ToLower(last) {
			return false
		}
		s = s[:len(s)-size]
		if len(s) > 0 { // otherwise first and last were the same character
			_, size = utf8.DecodeRuneInString(s)
			s = s[size:]
		}
	}
	return true
}
