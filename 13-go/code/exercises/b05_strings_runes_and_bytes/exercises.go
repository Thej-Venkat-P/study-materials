// Package b05 holds the exercises for "Strings, runes and bytes".
// Replace the lines marked with TODO, then run
//
//	go test ./exercises/b05...
package b05

// Reverse returns the characters of s in reverse order. This code has a bug.
func Reverse(s string) string { // TODO: exercise 1, find the bug and repair it
	b := []byte(s)
	for i, j := 0, len(b)-1; i < j; i, j = i+1, j-1 {
		b[i], b[j] = b[j], b[i]
	}
	return string(b)
}

// Initials returns the first character of each word: "AL" for "Ada Lovelace".
func Initials(name string) string {
	return "" // TODO: exercise 2
}

// SumList adds the numbers in a text such as "3, 4,5". Spaces around a number are fine.
// For anything that isn't a whole number it returns 0 and the error.
func SumList(text string) (int, error) {
	return 0, nil // TODO: exercise 3
}

// Shorten returns s if it has at most n characters.
// Otherwise it returns the first n characters, followed by "…".
func Shorten(s string, n int) string {
	return "" // TODO: exercise 4
}

// Encode writes each run of equal characters as the character and its count: "aaab" becomes "a3b1".
func Encode(s string) string {
	return "" // TODO: exercise 5
}

// IsPalindrome reports whether s reads the same in both directions.
// It looks only at letters and digits, ignores upper and lower case, and allocates no memory.
func IsPalindrome(s string) bool {
	return false // TODO: exercise 6
}
