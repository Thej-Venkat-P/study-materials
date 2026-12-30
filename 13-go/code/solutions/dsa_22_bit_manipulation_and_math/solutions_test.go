package dsa22

import (
	"math"
	"math/big"
	"math/bits"
	"math/rand/v2"
	"reflect"
	"testing"
)

func TestSingleNumber(t *testing.T) {
	tests := []struct {
		nums []int
		want int
	}{
		{[]int{2, 2, 1}, 1}, {[]int{4, 1, 2, 1, 2}, 4}, {[]int{-7}, -7}, {nil, 0},
	}
	for _, tc := range tests {
		if got := singleNumber(tc.nums); got != tc.want {
			t.Errorf("singleNumber(%v) = %d, want %d", tc.nums, got, tc.want)
		}
	}
}

func TestHammingWeight(t *testing.T) {
	for n, want := range map[int]int{0: 0, 11: 3, 128: 1, 2_147_483_645: 30, -1: 32} {
		if got := hammingWeight(n); got != want {
			t.Errorf("hammingWeight(%d) = %d, want %d", n, got, want)
		}
	}
}

func TestGetSum(t *testing.T) {
	tests := [][2]int{{1, 2}, {-2, 3}, {-12, -8}, {5, -5}, {0, 0}, {math.MaxInt, 1}}
	rng := rand.New(rand.NewPCG(1, 2))
	for range 1000 {
		tests = append(tests, [2]int{rng.IntN(2001) - 1000, rng.IntN(2001) - 1000})
	}
	for _, tc := range tests {
		if got := getSum(tc[0], tc[1]); got != tc[0]+tc[1] {
			t.Fatalf("getSum(%d, %d) = %d, want %d", tc[0], tc[1], got, tc[0]+tc[1])
		}
	}
}

func TestRotate(t *testing.T) {
	tests := []struct{ in, want [][]int }{
		{[][]int{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}, [][]int{{7, 4, 1}, {8, 5, 2}, {9, 6, 3}}},
		{[][]int{{1, 2}, {3, 4}}, [][]int{{3, 1}, {4, 2}}},
		{[][]int{{1}}, [][]int{{1}}},
		{nil, nil},
	}
	for _, tc := range tests {
		rotate(tc.in)
		if !reflect.DeepEqual(tc.in, tc.want) {
			t.Errorf("rotate gave %v, want %v", tc.in, tc.want)
		}
	}
}

func TestModPow(t *testing.T) {
	tests := []struct{ base, exp, m, want uint64 }{
		{3, 13, 1_000, 323},
		{2, 10, 1_000_000_007, 1_024},
		{5, 0, 7, 1},
		{5, 0, 1, 0}, // everything is 0 modulo 1
		{7, 1_000_000_006, 1_000_000_007, 1},
		{math.MaxUint64 - 1, 2, math.MaxUint64, 1}, // needs the 128-bit product
	}
	for _, tc := range tests {
		if got := modPow(tc.base, tc.exp, tc.m); got != tc.want {
			t.Errorf("modPow(%d, %d, %d) = %d, want %d", tc.base, tc.exp, tc.m, got, tc.want)
		}
	}
}

// math/big is the simple and slow version of modPow; math/bits of hammingWeight.
func TestRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	big64 := func(x uint64) *big.Int { return new(big.Int).SetUint64(x) }
	for range 500 {
		base, exp, m := rng.Uint64(), rng.Uint64N(1000), 1+rng.Uint64N(math.MaxUint64)
		want := new(big.Int).Exp(big64(base), big64(exp), big64(m)).Uint64()
		if got := modPow(base, exp, m); got != want {
			t.Fatalf("modPow(%d, %d, %d) = %d, want %d", base, exp, m, got, want)
		}
		n := int(int32(rng.Uint32()))
		if got, want := hammingWeight(n), bits.OnesCount32(uint32(n)); got != want {
			t.Fatalf("hammingWeight(%d) = %d, want %d", n, got, want)
		}
	}
}
