// Strings and bytes for DSA: a runnable tour of the lesson.
//
//	go run ./examples/d04...
//	go test -bench . ./examples/d04...   (the timings of sections 3, 4 and 5)
package main

import (
	"fmt"
	"slices"
	"strings"
)

func main() {
	letters()
	counters()
	arrayKeys()
	building()
	substrings()
	whenRunes()
	windowOfLetters()
	aroundTheCentre()
}

func letters() {
	fmt.Println("== 1. a letter is a small number ==")
	s := "go7"
	fmt.Println(s[0], s[0]-'a', s[2]-'0')
	fmt.Printf("%T %c %q\n", s[0], s[0], string(s[0]))
	c := byte('A')
	fmt.Println(c-'a', c|0x20 == 'a') // below zero wraps around
}

// LeetCode 242, Valid Anagram.
func isAnagram(s string, t string) bool {
	return countLetters(s) == countLetters(t)
}

func countLetters(s string) [26]int {
	var counts [26]int
	for i := range len(s) {
		counts[s[i]-'a']++
	}
	return counts
}

func counters() {
	fmt.Println("\n== 2. counting with an array ==")
	counts := countLetters("banana")
	fmt.Println(counts[0], counts['n'-'a'], counts['z'-'a'])
	fmt.Println(isAnagram("listen", "silent"), isAnagram("rat", "car"))
}

func arrayKeys() {
	fmt.Println("\n== 3. an array as map key ==")
	groups := map[[26]int]int{}
	for _, w := range []string{"eat", "tea", "tan", "ate", "nat", "bat"} {
		groups[countLetters(w)]++
	}
	fmt.Println(len(groups), groups[countLetters("aet")])

	b := []byte("listen")
	slices.Sort(b)
	fmt.Println(string(b)) // the other common key
}

func shift(s string, k int) string {
	b := []byte(s) // a copy that we may change
	for i, c := range b {
		b[i] = 'a' + (c-'a'+byte(k%26))%26
	}
	return string(b)
}

func building() {
	fmt.Println("\n== 4. building a result ==")
	fmt.Println(shift("xyz", 3), shift("abc", 1_000_000_000))

	var digits []byte
	for n := 2026; n > 0; n /= 10 {
		digits = append(digits, byte('0'+n%10))
	}
	slices.Reverse(digits) // appended from the back, so turn it round once
	fmt.Println(string(digits))

	var sb strings.Builder
	for i, w := range []string{"to", "be"} {
		if i > 0 {
			sb.WriteByte(' ')
		}
		sb.WriteString(w)
	}
	fmt.Println(sb.String())
}

func substrings() {
	fmt.Println("\n== 5. substrings are free to cut ==")
	s := "ACGTACGTAC"
	const k = 4
	seen := map[string]int{}
	for i := 0; i+k <= len(s); i++ {
		seen[s[i:i+k]]++ // no copy: the key points into s
	}
	fmt.Println(len(seen), seen["ACGT"], seen["GTAC"])
}

func isPalindrome(s []rune) bool {
	for i, j := 0, len(s)-1; i < j; i, j = i+1, j-1 {
		if s[i] != s[j] {
			return false
		}
	}
	return true
}

func whenRunes() {
	fmt.Println("\n== 6. when you need runes ==")
	s := "été"
	b := []byte(s)
	slices.Reverse(b)
	fmt.Println(string(b) == s, isPalindrome([]rune(s)))
	counts := map[rune]int{}
	for _, r := range "été" {
		counts[r]++
	}
	fmt.Println(counts['é'], counts['t'])
}

// LeetCode 438, Find All Anagrams in a String.
func findAnagrams(s string, p string) []int {
	if len(p) > len(s) {
		return nil
	}
	want := countLetters(p)
	window := countLetters(s[:len(p)])
	var out []int
	if window == want {
		out = append(out, 0)
	}
	for i := len(p); i < len(s); i++ {
		window[s[i]-'a']++        // comes in
		window[s[i-len(p)]-'a']-- // goes out
		if window == want {
			out = append(out, i-len(p)+1)
		}
	}
	return out
}

func windowOfLetters() {
	fmt.Println("\n== 7. a window of letters ==")
	fmt.Println(findAnagrams("cbaebabacd", "abc"))
}

// LeetCode 647, Palindromic Substrings.
func countSubstrings(s string) int {
	grow := func(left, right int) int {
		n := 0
		for left >= 0 && right < len(s) && s[left] == s[right] {
			n++
			left--
			right++
		}
		return n
	}
	total := 0
	for i := range len(s) {
		total += grow(i, i)   // odd length, the centre is a letter
		total += grow(i, i+1) // even length, the centre is a gap
	}
	return total
}

func aroundTheCentre() {
	fmt.Println("\n== 8. palindromes grow from the centre ==")
	fmt.Println(countSubstrings("abc"), countSubstrings("aaa"))
}
