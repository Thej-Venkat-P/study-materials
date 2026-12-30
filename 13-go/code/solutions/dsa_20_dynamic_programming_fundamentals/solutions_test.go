package dsa20

import (
	"math"
	"math/rand/v2"
	"strings"
	"testing"
)

func TestClimbStairs(t *testing.T) {
	for n, want := range map[int]int{1: 1, 2: 2, 5: 8, 45: 1_836_311_903} {
		if got := climbStairs(n); got != want {
			t.Errorf("climbStairs(%d) = %d, want %d", n, got, want)
		}
	}
}

func TestRob(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{6, 2, 3, 9, 4, 8}, 23},
		{[]int{2, 1, 1, 2}, 4},
		{[]int{5}, 5},
		{[]int{0, 0}, 0},
		{nil, 0},
	}
	for _, tc := range tests {
		if got := rob(tc.nums); got != tc.want {
			t.Errorf("rob(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestCoinChange(t *testing.T) {
	tests := []struct {
		coins        []int
		amount, want int
	}{
		{[]int{1, 3, 4}, 6, 2},
		{[]int{2}, 3, -1},
		{[]int{1}, 0, 0},
		{[]int{math.MaxInt32}, 2, -1},
		{nil, 1, -1},
	}
	for _, tc := range tests {
		if got := coinChange(tc.coins, tc.amount); got != tc.want {
			t.Errorf("coinChange(%v, %d) = %d, want %d", tc.coins, tc.amount, got, tc.want)
		}
	}
}

func TestNumDecodings(t *testing.T) {
	for s, want := range map[string]int{"226": 3, "12106": 2, "06": 0, "30": 0, "27": 1, "0": 0, "1": 1} {
		if got := numDecodings(s); got != want {
			t.Errorf("numDecodings(%q) = %d, want %d", s, got, want)
		}
	}
}

func TestWordBreak(t *testing.T) {
	tests := []struct {
		s     string
		words []string
		want  bool
	}{
		{"nowhereto", []string{"no", "now", "her", "here", "where", "to"}, true},
		{"nowhereto", []string{"now", "her", "to"}, false},
		{"aaaa", []string{"aaa", "aa"}, true},
		{"ab", []string{"b"}, false},
		{"", nil, true},
	}
	for _, tc := range tests {
		if got := wordBreak(tc.s, tc.words); got != tc.want {
			t.Errorf("wordBreak(%q, %q) = %v, want %v", tc.s, tc.words, got, tc.want)
		}
	}
}

// bruteCoins tries every choice of the next coin.
func bruteCoins(coins []int, amount int) int {
	if amount == 0 {
		return 0
	}
	best := -1
	for _, c := range coins {
		if c <= amount {
			if k := bruteCoins(coins, amount-c); k >= 0 && (best < 0 || k+1 < best) {
				best = k + 1
			}
		}
	}
	return best
}

// bruteBreak tries every word as the first one.
func bruteBreak(s string, words []string) bool {
	if s == "" {
		return true
	}
	for _, w := range words {
		if rest, ok := strings.CutPrefix(s, w); ok && bruteBreak(rest, words) {
			return true
		}
	}
	return false
}

func TestRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	word := func(n int) string {
		b := make([]byte, n)
		for i := range b {
			b[i] = "ab"[rng.IntN(2)]
		}
		return string(b)
	}
	for range 500 {
		coins := []int{1 + rng.IntN(7), 1 + rng.IntN(7)}
		amount := rng.IntN(15)
		if got, want := coinChange(coins, amount), bruteCoins(coins, amount); got != want {
			t.Fatalf("coinChange(%v, %d) = %d, want %d", coins, amount, got, want)
		}
		s := word(rng.IntN(10))
		words := []string{word(1 + rng.IntN(3)), word(1 + rng.IntN(3)), word(1 + rng.IntN(3))}
		if got, want := wordBreak(s, words), bruteBreak(s, words); got != want {
			t.Fatalf("wordBreak(%q, %q) = %v, want %v", s, words, got, want)
		}
	}
}
