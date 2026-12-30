package b04

import (
	"maps"
	"slices"
	"testing"
)

func TestWithout(t *testing.T) {
	tests := []struct {
		name string
		i    int
		want []int
	}{
		{"first", 0, []int{20, 30, 40}},
		{"middle", 1, []int{10, 30, 40}},
		{"last", 3, []int{10, 20, 30}},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			s := []int{10, 20, 30, 40}
			if got := Without(s, tc.i); !slices.Equal(got, tc.want) {
				t.Errorf("Without(s, %d) = %v, want %v", tc.i, got, tc.want)
			}
			if !slices.Equal(s, []int{10, 20, 30, 40}) {
				t.Errorf("the input changed to %v", s)
			}
		})
	}
}

func TestWordCount(t *testing.T) {
	got := WordCount("The cat saw the other cat\n and THE dog")
	want := map[string]int{"the": 3, "cat": 2, "saw": 1, "other": 1, "and": 1, "dog": 1}
	if !maps.Equal(got, want) {
		t.Errorf("got %v, want %v", got, want)
	}
	if got := WordCount("  "); len(got) != 0 {
		t.Errorf("a text without words gives %v", got)
	}
}

func TestChunk(t *testing.T) {
	s := []int{1, 2, 3, 4, 5}
	got := Chunk(s, 2)
	want := [][]int{{1, 2}, {3, 4}, {5}}
	if !slices.EqualFunc(got, want, slices.Equal[[]int]) {
		t.Fatalf("Chunk(%v, 2) = %v, want %v", s, got, want)
	}
	_ = append(got[0], 99)
	if got[1][0] != 3 {
		t.Errorf("an append to piece 0 changed piece 1 to %v", got[1])
	}
	if got := Chunk([]int{1, 2}, 2); len(got) != 1 {
		t.Errorf("Chunk([1 2], 2) = %v, want one piece", got)
	}
	if got := Chunk(nil, 3); len(got) != 0 {
		t.Errorf("Chunk(nil, 3) = %v, want no piece", got)
	}
}

func TestDropZeros(t *testing.T) {
	s := []int{0, 1, 0, 0, 2, 3, 0}
	got := DropZeros(s)
	if !slices.Equal(got, []int{1, 2, 3}) {
		t.Fatalf("got %v, want [1 2 3]", got)
	}
	if &got[0] != &s[0] {
		t.Error("the result lives in a new array")
	}
	if got := DropZeros([]int{0, 0}); len(got) != 0 {
		t.Errorf("only zeros: got %v", got)
	}
}

func TestTopK(t *testing.T) {
	counts := map[string]int{"tea": 5, "milk": 2, "coffee": 5, "water": 9, "juice": 1}
	tests := []struct {
		k    int
		want []string
	}{
		{1, []string{"water"}},
		{3, []string{"water", "coffee", "tea"}},
		{99, []string{"water", "coffee", "tea", "milk", "juice"}},
	}
	for _, tc := range tests {
		if got := TopK(counts, tc.k); !slices.Equal(got, tc.want) {
			t.Errorf("TopK(counts, %d) = %v, want %v", tc.k, got, tc.want)
		}
	}
}

func TestSubsets(t *testing.T) {
	got := Subsets([]int{1, 2, 3})
	slices.SortFunc(got, slices.Compare[[]int])
	want := [][]int{{}, {1}, {1, 2}, {1, 2, 3}, {1, 3}, {2}, {2, 3}, {3}}
	if !slices.EqualFunc(got, want, slices.Equal[[]int]) {
		t.Errorf("got  %v\nwant %v", got, want)
	}
}
