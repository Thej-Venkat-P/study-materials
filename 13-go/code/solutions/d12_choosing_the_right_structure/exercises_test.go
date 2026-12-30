package d12

import (
	"fmt"
	"slices"
	"strings"
	"testing"
)

func TestTopKFrequent(t *testing.T) {
	tests := []struct {
		nums []int
		k    int
		want []int // sorted
	}{
		{[]int{4, 4, 4, 6, 6, 9}, 2, []int{4, 6}},
		{[]int{-1}, 1, []int{-1}},
		{[]int{5, 3, 5, 3, 5, 8, 8, 8, 8}, 1, []int{8}},
	}
	for _, tc := range tests {
		got := slices.Sorted(slices.Values(topKFrequent(slices.Clone(tc.nums), tc.k)))
		if !slices.Equal(got, tc.want) {
			t.Errorf("topKFrequent(%v, %d) = %v (sorted), want %v", tc.nums, tc.k, got, tc.want)
		}
	}
}

func TestLengthOfLIS(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{8, 2, 5, 3, 4, 9, 1}, 4},
		{[]int{7, 7, 7}, 1},
		{[]int{1, 2, 3}, 3},
		{[]int{3, 2, 1}, 1},
		{[]int{0, 1, 0, 3, 2, 3}, 4},
	}
	for _, tc := range tests {
		if got := lengthOfLIS(slices.Clone(tc.nums)); got != tc.want {
			t.Errorf("lengthOfLIS(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
	big := make([]int, 200_000)
	for i := range big {
		big[i] = i
	}
	if got := lengthOfLIS(big); got != len(big) { // O(n log n) is quick, O(n²) needs many seconds
		t.Errorf("200,000 rising numbers: got %d", got)
	}
}

func TestSuggestedProducts(t *testing.T) {
	products := []string{"teapot", "table", "tea", "lamp", "team", "teak", "bed"}
	tests := []struct{ word, want string }{
		{"tea", "[[table tea teak] [tea teak team] [tea teak team]]"},
		{"tent", "[[table tea teak] [tea teak team] [] []]"},
		{"x", "[[]]"},
	}
	for _, tc := range tests {
		got := suggestedProducts(slices.Clone(products), tc.word)
		if fmt.Sprint(got) != tc.want {
			t.Errorf("suggestedProducts(%v, %q) = %v, want %s", products, tc.word, got, tc.want)
		}
	}
}

func TestAccountsMerge(t *testing.T) {
	tests := []struct {
		name string
		in   []string
		want string
	}{
		{"two of three", []string{"Ada a1 a2", "Ada a3", "Ada a2 a4"}, "Ada a1 a2 a4|Ada a3"},
		{"same name, other person", []string{"Bob b1", "Bob b2"}, "Bob b1|Bob b2"},
		{"a chain", []string{"Cleo c1 c2", "Cleo c3 c4", "Cleo c2 c3"}, "Cleo c1 c2 c3 c4"},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			var in [][]string
			for _, line := range tc.in {
				in = append(in, strings.Fields(line))
			}
			var lines []string
			for _, account := range accountsMerge(in) {
				lines = append(lines, strings.Join(account, " "))
			}
			slices.Sort(lines)
			if got := strings.Join(lines, "|"); got != tc.want {
				t.Errorf("accountsMerge(%q) = %q, want %q", tc.in, got, tc.want)
			}
		})
	}
}

func TestTwitter(t *testing.T) {
	tw := Constructor()
	feed := func(step string, user int, want ...int) {
		t.Helper()
		if got := tw.GetNewsFeed(user); !slices.Equal(got, want) {
			t.Fatalf("%s: GetNewsFeed(%d) = %v, want %v", step, user, got, want)
		}
	}
	tw.PostTweet(1, 501)
	feed("one message", 1, 501)
	feed("no message", 2)
	tw.Follow(1, 2)
	tw.PostTweet(2, 602)
	tw.PostTweet(1, 503)
	feed("1 follows 2", 1, 503, 602, 501)
	tw.Unfollow(1, 2)
	tw.Unfollow(1, 7) // nothing to do
	feed("1 follows nobody", 1, 503, 501)
	tw.Follow(2, 1)
	for id := range 9 {
		tw.PostTweet(1, id)
	}
	feed("only the ten newest", 2, 8, 7, 6, 5, 4, 3, 2, 1, 0, 503)
}

func TestNumBusesToDestination(t *testing.T) {
	tests := []struct {
		routes         [][]int
		source, target int
		want           int
	}{
		{[][]int{{4, 8, 5}, {5, 9, 2}}, 4, 2, 2},
		{[][]int{{4, 8, 5}, {5, 9, 2}}, 6, 6, 0},
		{[][]int{{1, 2}, {3, 4}}, 1, 4, -1},
		{[][]int{{1, 2, 3}, {3, 4}, {4, 5}, {2, 5}}, 1, 5, 2},
		{[][]int{{1, 9}}, 1, 9, 1},
	}
	for _, tc := range tests {
		if got := numBusesToDestination(tc.routes, tc.source, tc.target); got != tc.want {
			t.Errorf("numBusesToDestination(%v, %d, %d) = %d, want %d", tc.routes, tc.source, tc.target, got, tc.want)
		}
	}
}
