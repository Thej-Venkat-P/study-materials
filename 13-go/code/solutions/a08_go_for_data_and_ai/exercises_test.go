package a08

import (
	"context"
	"errors"
	"math"
	"slices"
	"strings"
	"testing"
	"testing/synctest"
	"time"
)

func length(v []float32) float64 {
	var sum float64
	for _, x := range v {
		sum += float64(x) * float64(x)
	}
	return math.Sqrt(sum)
}

func TestNormalize(t *testing.T) {
	v := []float32{3, 0, -4}
	got := Normalize(v)
	want := []float32{0.6, 0, -0.8}
	if len(got) != len(want) {
		t.Fatalf("Normalize(%v) = %v, want %v", v, got, want)
	}
	for i := range want {
		if math.Abs(float64(got[i]-want[i])) > 1e-6 {
			t.Fatalf("Normalize(%v) = %v, want %v", v, got, want)
		}
	}
	if !slices.Equal(v, []float32{3, 0, -4}) {
		t.Errorf("Normalize changed its argument to %v", v)
	}
	for _, v := range [][]float32{{3e30, 4e30}, {3e-30, 4e-30}, {5}} {
		if got := Normalize(v); len(got) != len(v) || math.Abs(length(got)-1) > 1e-6 {
			t.Errorf("Normalize(%v) = %v with length %v, want length 1", v, got, length(got))
		}
	}
	for _, v := range [][]float32{{0, 0}, {}, nil} {
		if got := Normalize(v); got != nil {
			t.Errorf("Normalize(%v) = %v, want nil", v, got)
		}
	}
}

func TestChunks(t *testing.T) {
	tests := []struct {
		name          string
		text          string
		size, overlap int
		want          []string
	}{
		{"no overlap", "abcdefgh", 3, 0, []string{"abc", "def", "gh"}},
		{"overlap", "abcdefgh", 4, 1, []string{"abcd", "defg", "gh"}},
		{"ends exactly", "abcdefg", 4, 1, []string{"abcd", "defg"}},
		{"one piece", "abc", 10, 3, []string{"abc"}},
		{"exactly one piece", "abcd", 4, 2, []string{"abcd"}},
		{"runes, not bytes", "żółty 🙂 kot", 7, 2, []string{"żółty 🙂", " 🙂 kot"}},
		{"empty text", "", 4, 1, nil},
		{"size 0", "abc", 0, 0, nil},
		{"overlap as large as size", "abc", 2, 2, nil},
		{"negative overlap", "abc", 2, -1, nil},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if got := Chunks(tc.text, tc.size, tc.overlap); !slices.Equal(got, tc.want) {
				t.Errorf("Chunks(%q, %d, %d) = %q, want %q", tc.text, tc.size, tc.overlap, got, tc.want)
			}
		})
	}
	long := strings.Repeat("ä", 200_000)
	if got := len(Chunks(long, 1000, 100)); got != 223 {
		t.Errorf("a text of 200,000 letters gives %d pieces, want 223", got)
	}
}

func TestQuantize(t *testing.T) {
	v := []float32{0.5, -1, 0.25, 0}
	codes, scale := Quantize(v)
	if want := []int8{64, -127, 32, 0}; !slices.Equal(codes, want) {
		t.Errorf("codes of %v = %v, want %v", v, codes, want)
	}
	if math.Abs(float64(scale)-1.0/127) > 1e-6 {
		t.Errorf("scale = %v, want 1/127", scale)
	}
	codes, scale = Quantize([]float32{0, 0})
	if !slices.Equal(codes, []int8{0, 0}) || scale != 0 {
		t.Errorf("Quantize([0 0]) = %v, %v, want [0 0], 0", codes, scale)
	}
}

func TestDotInt8(t *testing.T) {
	if got := DotInt8([]int8{1, 2, 3}, []int8{4, -5, 6}); got != 12 {
		t.Errorf("DotInt8([1 2 3], [4 -5 6]) = %d, want 12", got)
	}
	a := slices.Repeat([]int8{127}, 1000)
	if got := DotInt8(a, a); got != 127*127*1000 {
		t.Errorf("1000 times 127*127 = %d, want %d", got, 127*127*1000)
	}
}

// after returns a shard that answers after d. If stubborn is true, it ignores ctx.
func after(d time.Duration, stubborn bool, hits []Hit, err error) Shard {
	return func(ctx context.Context, _ []float32, k int) ([]Hit, error) {
		done := ctx.Done()
		if stubborn {
			done = nil
		}
		select {
		case <-time.After(d):
			return hits[:min(k, len(hits))], err
		case <-done:
			return nil, ctx.Err()
		}
	}
}

func TestGather(t *testing.T) {
	red := []Hit{{"r1", 0.9}, {"r2", 0.5}, {"r3", 0.1}}
	blue := []Hit{{"b1", 0.8}, {"b2", 0.5}}
	best := []Hit{{"x", 1}}
	tests := []struct {
		name    string
		shards  []Shard
		k       int
		want    []Hit
		missing int
		took    time.Duration
	}{
		{
			"all at the same time",
			[]Shard{after(30*time.Millisecond, false, red, nil), after(20*time.Millisecond, false, blue, nil)},
			4, []Hit{{"r1", 0.9}, {"b1", 0.8}, {"b2", 0.5}, {"r2", 0.5}}, 0, 30 * time.Millisecond,
		},
		{
			"fewer hits than k",
			[]Shard{after(0, false, blue, nil), after(0, false, nil, nil)},
			10, blue, 0, 0,
		},
		{
			"a shard fails",
			[]Shard{after(10*time.Millisecond, false, best, errors.New("disk")), after(20*time.Millisecond, false, blue, nil)},
			1, blue[:1], 1, 20 * time.Millisecond,
		},
		{
			"too late",
			[]Shard{after(time.Hour, false, best, nil), after(20*time.Millisecond, false, blue, nil)},
			1, blue[:1], 1, 100 * time.Millisecond,
		},
		{
			"too late, and ignores ctx",
			[]Shard{after(time.Hour, true, best, nil), after(20*time.Millisecond, false, blue, nil)},
			1, blue[:1], 1, 100 * time.Millisecond,
		},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) { // the clock of the test, not the real one
				ctx, cancel := context.WithTimeout(t.Context(), 100*time.Millisecond)
				defer cancel()
				start := time.Now()
				got, missing := Gather(ctx, tc.shards, []float32{1}, tc.k)
				if took := time.Since(start); took != tc.took {
					t.Errorf("Gather took %v, want %v", took, tc.took)
				}
				if !slices.Equal(got, tc.want) || missing != tc.missing {
					t.Errorf("Gather = %v, %d missing, want %v, %d missing", got, missing, tc.want, tc.missing)
				}
				time.Sleep(2 * time.Hour) // now the late shard has answered, too
			})
		})
	}
}
