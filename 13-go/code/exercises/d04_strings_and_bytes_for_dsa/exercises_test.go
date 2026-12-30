package d04

import (
	"slices"
	"strings"
	"testing"
)

func TestCanConstruct(t *testing.T) {
	tests := []struct {
		note, magazine string
		want           bool
	}{
		{"aa", "aab", true},
		{"aa", "ab", false},
		{"", "xyz", true},
		{"abc", "", false},
	}
	for _, tc := range tests {
		if got := canConstruct(tc.note, tc.magazine); got != tc.want {
			t.Errorf("canConstruct(%q, %q) = %t, want %t", tc.note, tc.magazine, got, tc.want)
		}
	}
}

func TestAddStrings(t *testing.T) {
	tests := []struct{ a, b, want string }{
		{"11", "123", "134"},
		{"456", "77", "533"},
		{"0", "0", "0"},
		{"1", "999", "1000"},
		{"99999999999999999999999", "1", "100000000000000000000000"}, // too large for an int
	}
	for _, tc := range tests {
		if got := addStrings(tc.a, tc.b); got != tc.want {
			t.Errorf("addStrings(%q, %q) = %q, want %q", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestGroupAnagrams(t *testing.T) {
	got := groupAnagrams([]string{"eat", "tea", "tan", "ate", "nat", "bat"})
	for _, group := range got {
		slices.Sort(group)
	}
	slices.SortFunc(got, slices.Compare[[]string]) // any order is fine, so sort before comparing
	want := [][]string{{"ate", "eat", "tea"}, {"bat"}, {"nat", "tan"}}
	if !slices.EqualFunc(got, want, slices.Equal[[]string]) {
		t.Errorf("got %v, want %v", got, want)
	}
	if got := groupAnagrams([]string{""}); len(got) != 1 {
		t.Errorf("one empty word: got %d groups, want 1", len(got))
	}
}

func TestLengthOfLongestSubstring(t *testing.T) {
	tests := []struct {
		s    string
		want int
	}{
		{"abcabcbb", 3},
		{"bbbbb", 1},
		{"pwwkew", 3},
		{"abba", 2}, // the left end must not move back
		{"a b!a", 4},
		{"", 0},
	}
	for _, tc := range tests {
		if got := lengthOfLongestSubstring(tc.s); got != tc.want {
			t.Errorf("lengthOfLongestSubstring(%q) = %d, want %d", tc.s, got, tc.want)
		}
	}
}

func TestLongestPalindrome(t *testing.T) {
	tests := []struct {
		s    string
		want []string // one of these
	}{
		{"babad", []string{"bab", "aba"}},
		{"cbbd", []string{"bb"}},
		{"a", []string{"a"}},
		{"xracecarx", []string{"xracecarx"}},
		{"forgeeksskeegfor", []string{"geeksskeeg"}},
	}
	for _, tc := range tests {
		if got := longestPalindrome(tc.s); !slices.Contains(tc.want, got) {
			t.Errorf("longestPalindrome(%q) = %q, want one of %q", tc.s, got, tc.want)
		}
	}
}

func TestMinWindow(t *testing.T) {
	tests := []struct{ s, t, want string }{
		{"ADOBECODEBANC", "ABC", "BANC"},
		{"a", "a", "a"},
		{"a", "aa", ""},
		{"aabbc", "abb", "abb"},
		{strings.Repeat("x", 1000) + "yz", "zy", "yz"},
	}
	for _, tc := range tests {
		if got := minWindow(tc.s, tc.t); got != tc.want {
			t.Errorf("minWindow(%q, %q) = %q, want %q", tc.s, tc.t, got, tc.want)
		}
	}
}
