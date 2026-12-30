// Package d04 holds the solutions for "Strings and bytes for DSA".
package d04

import (
	"maps"
	"slices"
)

// LeetCode 383, Ransom Note.
func canConstruct(ransomNote string, magazine string) bool {
	var stock [26]int
	for i := range len(magazine) {
		stock[magazine[i]-'a']++
	}
	for i := range len(ransomNote) {
		c := ransomNote[i] - 'a'
		if stock[c] == 0 {
			return false
		}
		stock[c]--
	}
	return true
}

// LeetCode 415, Add Strings.
func addStrings(num1 string, num2 string) string {
	var out []byte
	carry := 0
	for i, j := len(num1)-1, len(num2)-1; i >= 0 || j >= 0 || carry > 0; i, j = i-1, j-1 {
		sum := carry
		if i >= 0 {
			sum += int(num1[i] - '0')
		}
		if j >= 0 {
			sum += int(num2[j] - '0')
		}
		out = append(out, byte('0'+sum%10))
		carry = sum / 10
	}
	slices.Reverse(out)
	return string(out)
}

// LeetCode 49, Group Anagrams.
func groupAnagrams(strs []string) [][]string {
	groups := map[[26]int][]string{}
	for _, s := range strs {
		var key [26]int
		for i := range len(s) {
			key[s[i]-'a']++
		}
		groups[key] = append(groups[key], s)
	}
	return slices.Collect(maps.Values(groups))
}

// LeetCode 3, Longest Substring Without Repeating Characters.
func lengthOfLongestSubstring(s string) int {
	var next [256]int // byte -> the index after its last position; 0 means "never seen"
	left, best := 0, 0
	for right := range len(s) {
		c := s[right]
		left = max(left, next[c]) // never move back
		next[c] = right + 1
		best = max(best, right-left+1)
	}
	return best
}

// LeetCode 5, Longest Palindromic Substring.
func longestPalindrome(s string) string {
	best := ""
	grow := func(left, right int) {
		for left >= 0 && right < len(s) && s[left] == s[right] {
			left--
			right++
		}
		if right-left-1 > len(best) { // the last step went one too far on both sides
			best = s[left+1 : right]
		}
	}
	for i := range len(s) {
		grow(i, i)
		grow(i, i+1)
	}
	return best
}

// LeetCode 76, Minimum Window Substring.
func minWindow(s string, t string) string {
	var need [256]int // how many of each byte are still missing; below 0: more than needed
	for i := range len(t) {
		need[t[i]]++
	}
	missing := len(t)
	bestStart, bestLen := 0, len(s)+1
	left := 0
	for right := range len(s) {
		if need[s[right]] > 0 {
			missing--
		}
		need[s[right]]--
		for missing == 0 { // valid: note it, then shrink
			if n := right - left + 1; n < bestLen {
				bestStart, bestLen = left, n
			}
			need[s[left]]++
			if need[s[left]] > 0 {
				missing++
			}
			left++
		}
	}
	if bestLen > len(s) {
		return ""
	}
	return s[bestStart : bestStart+bestLen]
}
