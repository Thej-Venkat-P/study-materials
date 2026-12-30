package dsa17

import (
	"math/rand/v2"
	"slices"
	"strings"
	"testing"
)

func TestTrie(t *testing.T) {
	trie := Constructor()
	if trie.Search("a") || trie.StartsWith("a") {
		t.Fatal("an empty trie finds nothing")
	}
	trie.Insert("apple")
	for word, want := range map[string]bool{"apple": true, "app": false, "apples": false} {
		if got := trie.Search(word); got != want {
			t.Errorf("Search(%q) = %v, want %v", word, got, want)
		}
	}
	if !trie.StartsWith("app") || trie.StartsWith("apx") {
		t.Error("StartsWith: want true for app and false for apx")
	}
	trie.Insert("app")
	if !trie.Search("app") {
		t.Error(`Search("app") after Insert("app") = false`)
	}
}

func TestWordDictionary(t *testing.T) {
	d := NewWordDictionary()
	for _, w := range []string{"bad", "dad", "mad"} {
		d.AddWord(w)
	}
	tests := map[string]bool{"pad": false, "bad": true, ".ad": true, "b..": true, "b.": false, "....": false, "": false}
	for pattern, want := range tests {
		if got := d.Search(pattern); got != want {
			t.Errorf("Search(%q) = %v, want %v", pattern, got, want)
		}
	}
}

func TestReplaceWords(t *testing.T) {
	tests := []struct {
		dictionary     []string
		sentence, want string
	}{
		{[]string{"cat", "bat", "rat"}, "the cattle was rattled by the battery", "the cat was rat by the bat"},
		{[]string{"a", "aa", "ab"}, "aadsf bb abc", "a bb a"}, // the shortest root wins
		{nil, "as it is", "as it is"},
	}
	for _, tc := range tests {
		if got := replaceWords(tc.dictionary, tc.sentence); got != tc.want {
			t.Errorf("replaceWords(%q, %q) = %q, want %q", tc.dictionary, tc.sentence, got, tc.want)
		}
	}
}

func TestFindWords(t *testing.T) {
	tests := []struct {
		rows        []string
		words, want []string
	}{
		{[]string{"oaan", "etae", "ihkr", "iflv"}, []string{"oath", "pea", "eat", "rain"}, []string{"eat", "oath"}},
		{[]string{"ab", "cd"}, []string{"abcb"}, nil}, // would need the same b twice
		{[]string{"aa", "aa"}, []string{"aa", "aaa"}, []string{"aa", "aaa"}},
		{[]string{"a"}, []string{"a"}, []string{"a"}},
	}
	for _, tc := range tests {
		var board [][]byte
		for _, r := range tc.rows {
			board = append(board, []byte(r))
		}
		got := findWords(board, tc.words)
		slices.Sort(got)
		if !slices.Equal(got, tc.want) {
			t.Errorf("findWords(%q, %q) = %q, want %q", tc.rows, tc.words, got, tc.want)
		}
	}
}

// The trie must agree with a loop over all words.
func TestTrieRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	word := func(letters string) string {
		b := make([]byte, 1+rng.IntN(4))
		for i := range b {
			b[i] = letters[rng.IntN(len(letters))]
		}
		return string(b)
	}
	for range 300 {
		d := NewWordDictionary()
		var words []string
		for range rng.IntN(8) {
			w := word("abc")
			words = append(words, w)
			d.AddWord(w)
		}
		pattern := word("abc.")
		want := slices.ContainsFunc(words, func(w string) bool {
			if len(w) != len(pattern) {
				return false
			}
			for i := range len(w) {
				if pattern[i] != '.' && pattern[i] != w[i] {
					return false
				}
			}
			return true
		})
		if got := d.Search(pattern); got != want {
			t.Fatalf("words %q: Search(%q) = %v, want %v", words, pattern, got, want)
		}
		prefix := word("abc")
		want = slices.ContainsFunc(words, func(w string) bool { return strings.HasPrefix(w, prefix) })
		if got := d.root.StartsWith(prefix); got != want {
			t.Fatalf("words %q: StartsWith(%q) = %v, want %v", words, prefix, got, want)
		}
	}
}
