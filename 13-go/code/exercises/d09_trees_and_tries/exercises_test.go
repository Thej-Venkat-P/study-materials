package d09

import (
	"math"
	"slices"
	"testing"
)

// newTree builds a tree from LeetCode's notation: level by level, nil for a missing child.
func newTree(values ...any) *TreeNode {
	if len(values) == 0 || values[0] == nil {
		return nil
	}
	root := &TreeNode{Val: values[0].(int)}
	waiting := []*TreeNode{root}
	for i := 1; i < len(values); i += 2 {
		n := waiting[0]
		waiting = waiting[1:]
		if values[i] != nil {
			n.Left = &TreeNode{Val: values[i].(int)}
			waiting = append(waiting, n.Left)
		}
		if i+1 < len(values) && values[i+1] != nil {
			n.Right = &TreeNode{Val: values[i+1].(int)}
			waiting = append(waiting, n.Right)
		}
	}
	return root
}

type tree []any

func TestDiameter(t *testing.T) {
	tests := []struct {
		tree tree
		want int
	}{
		{tree{1, 2, 3, 4, 5}, 3},
		{tree{1, 2}, 1},
		{tree{1}, 0},
		{tree{1, 2, nil, 3, 4, 5, nil, nil, 6}, 4}, // the longest way doesn't touch the root
	}
	for _, tc := range tests {
		if got := diameterOfBinaryTree(newTree(tc.tree...)); got != tc.want {
			t.Errorf("diameterOfBinaryTree(%v) = %d, want %d", tc.tree, got, tc.want)
		}
	}
}

func TestIsValidBST(t *testing.T) {
	tests := []struct {
		tree tree
		want bool
	}{
		{tree{2, 1, 3}, true},
		{tree{5, 1, 4, nil, nil, 3, 6}, false},
		{tree{5, 4, 7, nil, nil, 3, 8}, false},
		{tree{5, 2, 7, 1, 6}, false},
		{tree{2, 2, 3}, false},
		{tree{math.MaxInt32}, true},
	}
	for _, tc := range tests {
		if got := isValidBST(newTree(tc.tree...)); got != tc.want {
			t.Errorf("isValidBST(%v) = %t, want %t", tc.tree, got, tc.want)
		}
	}
}

func TestKthSmallest(t *testing.T) {
	values := tree{50, 30, 70, 20, 40, 60, 80}
	for i, want := range []int{20, 30, 40, 50, 60, 70, 80} {
		if got := kthSmallest(newTree(values...), i+1); got != want {
			t.Errorf("kthSmallest(%v, %d) = %d, want %d", values, i+1, got, want)
		}
	}
}

func TestLeaves(t *testing.T) {
	values := tree{3, 5, 1, 6, 2, 9, 8, nil, nil, 7, 4}
	if got, want := slices.Collect(leaves(newTree(values...))), []int{6, 7, 4, 9, 8}; !slices.Equal(got, want) {
		t.Errorf("leaves(%v) gives %v, want %v", values, got, want)
	}
	for v := range leaves(newTree(values...)) {
		if v == 7 {
			break // must stop without a panic
		}
	}
	if got := slices.Collect(leaves(nil)); len(got) != 0 {
		t.Errorf("leaves(nil) gives %v, want nothing", got)
	}
}

func TestLeafSimilar(t *testing.T) {
	tests := []struct {
		a, b tree
		want bool
	}{
		{tree{3, 5, 1, 6, 2, 9, 8, nil, nil, 7, 4}, tree{3, 5, 1, 6, 7, 4, 2, nil, nil, nil, nil, nil, nil, 9, 8}, true},
		{tree{1, 2, 3}, tree{1, 3, 2}, false},
		{tree{1, 2}, tree{2, 2}, true},
	}
	for _, tc := range tests {
		if got := leafSimilar(newTree(tc.a...), newTree(tc.b...)); got != tc.want {
			t.Errorf("leafSimilar(%v, %v) = %t, want %t", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestTrie(t *testing.T) {
	trie := Constructor()
	for _, w := range []string{"apple", "app", "bee"} {
		trie.Insert(w)
	}
	tests := []struct {
		text         string
		word, prefix bool
	}{
		{"apple", true, true},
		{"app", true, true},
		{"appl", false, true},
		{"apples", false, false},
		{"be", false, true},
		{"cat", false, false},
	}
	for _, tc := range tests {
		if got := trie.Search(tc.text); got != tc.word {
			t.Errorf("Search(%q) = %t, want %t", tc.text, got, tc.word)
		}
		if got := trie.StartsWith(tc.text); got != tc.prefix {
			t.Errorf("StartsWith(%q) = %t, want %t", tc.text, got, tc.prefix)
		}
	}
}

func TestFindWords(t *testing.T) {
	tests := []struct {
		board []string
		words []string
		want  []string
	}{
		{[]string{"cats", "ione", "drug"}, []string{"cats", "one", "rug", "rune", "ten"}, []string{"cats", "one", "rug", "rune"}},
		{[]string{"ab", "cd"}, []string{"abcb", "abdc", "ab", "aa"}, []string{"ab", "abdc"}},
		{[]string{"aaa"}, []string{"a", "aaa", "aaaa"}, []string{"a", "aaa"}},
	}
	for _, tc := range tests {
		var board [][]byte
		for _, row := range tc.board {
			board = append(board, []byte(row))
		}
		got := slices.Sorted(slices.Values(findWords(board, tc.words)))
		if !slices.Equal(got, tc.want) {
			t.Errorf("findWords(%v, %v) = %v (sorted), want %v", tc.board, tc.words, got, tc.want)
		}
	}
}
