package b02

import (
	"math"
	"testing"
)

func TestAverage(t *testing.T) {
	tests := []struct {
		a, b int
		want float64
	}{
		{2, 3, 2.5},
		{4, 4, 4},
		{-1, 0, -0.5},
	}
	for _, tc := range tests {
		if got := Average(tc.a, tc.b); got != tc.want {
			t.Errorf("Average(%d, %d) = %v, want %v", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestSizes(t *testing.T) {
	tests := []struct {
		name      string
		got, want int
	}{
		{"KiB", KiB, 1024},
		{"MiB", MiB, 1024 * 1024},
		{"GiB", GiB, 1024 * 1024 * 1024},
		{"TiB", TiB, 1024 * 1024 * 1024 * 1024},
	}
	for _, tc := range tests {
		if tc.got != tc.want {
			t.Errorf("%s = %d, want %d", tc.name, tc.got, tc.want)
		}
	}
}

func TestPrice(t *testing.T) {
	tests := []struct {
		cents    int
		member   bool
		want     int
		wantNote string
	}{
		{1000, false, 1000, "full price"},
		{1000, true, 900, "member price"},
	}
	for _, tc := range tests {
		got, note := Price(tc.cents, tc.member)
		if got != tc.want || note != tc.wantNote {
			t.Errorf("Price(%d, %t) = %d, %q, want %d, %q", tc.cents, tc.member, got, note, tc.want, tc.wantNote)
		}
	}
}

func TestAddDays(t *testing.T) {
	tests := []struct {
		d    Day
		n    int
		want Day
	}{
		{Monday, 1, Tuesday},
		{Sunday, 1, Monday},
		{Wednesday, 14, Wednesday},
		{Monday, -1, Sunday},
		{Tuesday, -9, Sunday},
	}
	for _, tc := range tests {
		if got := AddDays(tc.d, tc.n); got != tc.want {
			t.Errorf("AddDays(%d, %d) = %d, want %d", tc.d, tc.n, got, tc.want)
		}
	}
}

func TestAddClamped(t *testing.T) {
	tests := []struct{ a, b, want int8 }{
		{100, 20, 120},
		{100, 27, 127},
		{100, 100, 127},
		{-100, -100, -128},
		{-100, 100, 0},
	}
	for _, tc := range tests {
		if got := AddClamped(tc.a, tc.b); got != tc.want {
			t.Errorf("AddClamped(%d, %d) = %d, want %d", tc.a, tc.b, got, tc.want)
		}
	}
}

func TestOverflows(t *testing.T) {
	tests := []struct {
		a, b int64
		want bool
	}{
		{1, 2, false},
		{math.MaxInt64, 0, false},
		{math.MaxInt64, 1, true},
		{math.MinInt64, -1, true},
		{math.MinInt64, math.MaxInt64, false},
		{math.MinInt64, math.MinInt64, true},
	}
	for _, tc := range tests {
		if got := Overflows(tc.a, tc.b); got != tc.want {
			t.Errorf("Overflows(%d, %d) = %t, want %t", tc.a, tc.b, got, tc.want)
		}
	}
}
