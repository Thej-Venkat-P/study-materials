package i06

import (
	"fmt"
	"maps"
	"math/rand/v2"
	"slices"
	"strings"
	"testing"
	"testing/synctest"
	"time"
)

func TestMaxCases(t *testing.T) {
	cases := MaxCases()
	// failsOn returns the first case that f gets wrong.
	failsOn := func(f func([]int) int) (Case, bool) {
		for _, c := range cases {
			if len(c.In) == 0 {
				t.Fatal("a case with an empty slice: the function needs at least one number")
			}
			if f(slices.Clone(c.In)) != c.Want {
				return c, true
			}
		}
		return Case{}, false
	}
	if c, wrong := failsOn(slices.Max[[]int]); wrong {
		t.Errorf("your case %v wants %d, but the largest number is %d", c.In, c.Want, slices.Max(c.In))
	}
	mutants := map[string]func([]int) int{
		"returns the first number": func(s []int) int { return s[0] },
		"returns the last number":  func(s []int) int { return s[len(s)-1] },
		"forgets the first number": func(s []int) int { return slices.Max(append(s[1:], min(s[0], 0))) },
		"forgets the last number":  func(s []int) int { return slices.Max(append(s[:len(s)-1], min(s[len(s)-1], 0))) },
		"starts with zero":         func(s []int) int { return max(0, slices.Max(s)) },
		"ignores the minus": func(s []int) int {
			return slices.MaxFunc(s, func(a, b int) int { return max(a, -a) - max(b, -b) })
		},
	}
	for _, name := range slices.Sorted(maps.Keys(mutants)) {
		if _, caught := failsOn(mutants[name]); !caught {
			t.Errorf("no case catches a function that %s", name)
		}
	}
}

// fakeT writes down what AssertEqual does with it.
type fakeT struct {
	helper   bool
	messages []string
}

func (f *fakeT) Helper() { f.helper = true }
func (f *fakeT) Errorf(format string, args ...any) {
	f.messages = append(f.messages, fmt.Sprintf(format, args...))
}

func TestAssertEqual(t *testing.T) {
	var good fakeT
	AssertEqual(&good, []int{1, 2}, []int{1, 2})
	if len(good.messages) != 0 {
		t.Errorf("equal slices: reported %q", good.messages)
	}
	var bad fakeT
	AssertEqual(&bad, []int{1, 2}, []int{1, 3})
	if len(bad.messages) != 1 {
		t.Fatalf("different slices: %d messages, want 1", len(bad.messages))
	}
	if m := bad.messages[0]; !strings.Contains(m, "[1 2]") || !strings.Contains(m, "[1 3]") {
		t.Errorf("the message %q doesn't show both slices", m)
	}
	if !bad.helper {
		t.Error("t.Helper() wasn't called, so the error shows the wrong line")
	}
}

func TestJoinInts(t *testing.T) {
	tests := []struct {
		nums []int
		sep  string
		want string
	}{
		{nil, ", ", ""},
		{[]int{5}, ", ", "5"},
		{[]int{1, -20, 300}, ", ", "1, -20, 300"},
		{[]int{1, 2, 3}, "", "123"},
	}
	for _, tc := range tests {
		if got := JoinInts(tc.nums, tc.sep); got != tc.want {
			t.Errorf("JoinInts(%v, %q) = %q, want %q", tc.nums, tc.sep, got, tc.want)
		}
	}
	nums := make([]int, 1000)
	allocs := testing.AllocsPerRun(10, func() { JoinInts(nums, ",") })
	if allocs > 3 {
		t.Errorf("%.0f allocations for 1000 numbers, want at most 3", allocs)
	}
}

func BenchmarkJoinInts(b *testing.B) {
	nums := rand.New(rand.NewPCG(1, 2)).Perm(1000)
	b.ReportAllocs()
	for b.Loop() {
		JoinInts(nums, ",")
	}
}

func TestList(t *testing.T) {
	lists := [][]string{
		{"tea"},
		{"tea", "milk"},
		{"tea, green", "milk"},
		{"", ""},
		{`C:\`, "x"}, // found by the fuzzer
		{`\,`, `\\`},
	}
	for _, list := range lists {
		text := EncodeList(list)
		if got := DecodeList(text); !slices.Equal(got, list) {
			t.Errorf("EncodeList(%q) = %s, and back it is %q", list, text, got)
		}
	}
}

func FuzzList(f *testing.F) {
	f.Add("tea", "milk")
	f.Add("tea, green", "")
	f.Fuzz(func(t *testing.T, a, b string) {
		list := []string{a, b}
		text := EncodeList(list)
		if got := DecodeList(text); !slices.Equal(got, list) {
			t.Errorf("EncodeList(%q) = %s, and back it is %q", list, text, got)
		}
	})
}

func TestWaitReady(t *testing.T) {
	const s = time.Second
	tests := []struct {
		name         string
		readyAt      int // the number of the call that returns true
		pause, limit time.Duration
		want         bool
		calls        int
		elapsed      time.Duration
	}{
		{"at once", 1, 10 * s, 25 * s, true, 1, 0},
		{"third call", 3, 10 * s, 25 * s, true, 3, 20 * s},
		{"last chance", 3, 10 * s, 20 * s, true, 3, 20 * s},
		{"never", 99, 10 * s, 25 * s, false, 3, 20 * s},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) { // the clock in here is a fake
				start, calls := time.Now(), 0
				got := WaitReady(func() bool { calls++; return calls == tc.readyAt }, tc.pause, tc.limit)
				if got != tc.want || calls != tc.calls || time.Since(start) != tc.elapsed {
					t.Errorf("result %t after %d calls and %v, want %t after %d calls and %v",
						got, calls, time.Since(start), tc.want, tc.calls, tc.elapsed)
				}
			})
		})
	}
}

func TestShrink(t *testing.T) {
	long := strings.Repeat("some text, ", 400)
	tests := []struct {
		name  string
		input string
		fails func(string) bool
		want  string
	}{
		{"one character", "tea # milk", func(s string) bool { return strings.Contains(s, "#") }, "#"},
		{"everything is needed", "ab", func(s string) bool { return s == "ab" }, "ab"},
		{"always", "tea", func(string) bool { return true }, ""},
		{"far apart", "<" + long + ">", func(s string) bool { return strings.Contains(s, "<") && strings.Contains(s, ">") }, "<>"},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			calls := 0
			got := Shrink(tc.input, func(s string) bool { calls++; return tc.fails(s) })
			if got != tc.want {
				t.Errorf("got %.40q (%d bytes), want %q", got, len(got), tc.want)
			}
			if calls > 200 {
				t.Errorf("%d calls of fails, want at most 200: remove large pieces first", calls)
			}
		})
	}
}
