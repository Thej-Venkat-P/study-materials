// Package dsa17 holds the Go templates of the DSA lesson "Tries".
//
// Lesson: 08-dsa/17_tries.ipynb, section "In Go". Run: go test ./solutions/dsa_17...
package dsa17

import "strings"

// Trie is LeetCode 208, Implement Trie: one slot per letter a to z, nil where no word goes on.
type Trie struct {
	children [26]*Trie
	word     bool // a word ends here
}

// Constructor returns an empty trie.
func Constructor() Trie { return Trie{} }

// Insert adds word and creates the missing nodes on its way.
func (t *Trie) Insert(word string) {
	for i := range len(word) {
		c := word[i] - 'a'
		if t.children[c] == nil {
			t.children[c] = &Trie{}
		}
		t = t.children[c]
	}
	t.word = true
}

// find returns the node at the end of prefix, or nil if the way breaks off.
func (t *Trie) find(prefix string) *Trie {
	for i := 0; i < len(prefix) && t != nil; i++ {
		t = t.children[prefix[i]-'a']
	}
	return t
}

// Search says whether exactly this word was inserted.
func (t *Trie) Search(word string) bool {
	n := t.find(word)
	return n != nil && n.word
}

// StartsWith says whether an inserted word starts with prefix.
func (t *Trie) StartsWith(prefix string) bool { return t.find(prefix) != nil }

// WordDictionary is LeetCode 211, Design Add and Search Words: '.' matches any letter.
type WordDictionary struct{ root Trie }

// NewWordDictionary returns an empty dictionary. On LeetCode its name is Constructor.
func NewWordDictionary() WordDictionary { return WordDictionary{} }

// AddWord adds word.
func (d *WordDictionary) AddWord(word string) { d.root.Insert(word) }

// Search says whether an added word matches pattern.
func (d *WordDictionary) Search(pattern string) bool { return d.root.match(pattern) }

// match follows the letters of pattern; a '.' tries every child.
func (t *Trie) match(pattern string) bool {
	if t == nil {
		return false
	}
	if pattern == "" {
		return t.word
	}
	if pattern[0] != '.' {
		return t.children[pattern[0]-'a'].match(pattern[1:])
	}
	for _, child := range t.children {
		if child.match(pattern[1:]) { // a nil child answers false
			return true
		}
	}
	return false
}

// LeetCode 648, Replace Words: replace every word by its shortest root in the dictionary.
func replaceWords(dictionary []string, sentence string) string {
	roots := &Trie{}
	for _, r := range dictionary {
		roots.Insert(r)
	}
	words := strings.Split(sentence, " ")
	for i, w := range words {
		n := roots
		for j := 0; j < len(w) && n != nil; j++ {
			if n = n.children[w[j]-'a']; n != nil && n.word {
				words[i] = w[:j+1] // the first root that ends is the shortest
				break
			}
		}
	}
	return strings.Join(words, " ")
}

// LeetCode 212, Word Search II: one depth-first search over the board, led by a trie of all words.
func findWords(board [][]byte, words []string) []string {
	root := &Trie{}
	for _, w := range words {
		root.Insert(w)
	}
	var out []string
	var walk func(row, col int, n *Trie, path []byte)
	walk = func(row, col int, n *Trie, path []byte) {
		if row < 0 || row == len(board) || col < 0 || col == len(board[0]) || board[row][col] == '#' {
			return
		}
		letter := board[row][col]
		if n = n.children[letter-'a']; n == nil {
			return // no word goes on like this
		}
		path = append(path, letter)
		if n.word {
			out = append(out, string(path)) // string(path) is a copy
			n.word = false                  // report every word once
		}
		board[row][col] = '#' // this cell is in use
		walk(row-1, col, n, path)
		walk(row+1, col, n, path)
		walk(row, col-1, n, path)
		walk(row, col+1, n, path)
		board[row][col] = letter
	}
	for row := range board {
		for col := range board[row] {
			walk(row, col, root, nil)
		}
	}
	return out
}
