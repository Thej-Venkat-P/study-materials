package i02

import (
	"errors"
	"iter"
	"slices"
	"testing"
)

func TestEveryNth(t *testing.T) {
	third, second := EveryNth(3), EveryNth(2)
	var got, other []bool
	for range 6 {
		got = append(got, third())
		other = append(other, second())
	}
	if want := []bool{false, false, true, false, false, true}; !slices.Equal(got, want) {
		t.Errorf("six calls of EveryNth(3): got %v, want %v", got, want)
	}
	if want := []bool{false, true, false, true, false, true}; !slices.Equal(other, want) {
		t.Errorf("six calls of EveryNth(2): got %v, want %v", other, want)
	}
}

func TestMemoErr(t *testing.T) {
	errBusy := errors.New("busy")
	calls := map[string]int{}
	size := MemoErr(func(name string) (int, error) {
		calls[name]++
		if name == "slow" && calls[name] == 1 {
			return 0, errBusy // only the first call fails
		}
		return len(name), nil
	})
	for range 3 {
		if n, err := size("tea"); n != 3 || err != nil {
			t.Errorf(`size("tea") = %d, %v, want 3, nil`, n, err)
		}
	}
	if calls["tea"] != 1 {
		t.Errorf(`3 calls of size("tea") computed the result %d times, want 1`, calls["tea"])
	}
	if _, err := size("slow"); !errors.Is(err, errBusy) {
		t.Errorf(`first size("slow"): the error is %v, want %v`, err, errBusy)
	}
	if n, err := size("slow"); n != 4 || err != nil {
		t.Errorf(`second size("slow") = %d, %v, want 4, nil: an error must not be stored`, n, err)
	}
}

func TestRange(t *testing.T) {
	tests := []struct {
		start, stop, step int
		want              []int
	}{
		{0, 5, 1, []int{0, 1, 2, 3, 4}},
		{1, 10, 4, []int{1, 5, 9}},
		{5, 0, -2, []int{5, 3, 1}},
		{0, 5, -1, nil},
		{5, 0, 1, nil},
		{0, 5, 0, nil},
	}
	for _, tc := range tests {
		got := slices.Collect(Range(tc.start, tc.stop, tc.step))
		if !slices.Equal(got, tc.want) {
			t.Errorf("Range(%d, %d, %d) gives %v, want %v", tc.start, tc.stop, tc.step, got, tc.want)
		}
	}
	checkStops(t, "Range(0, 10, 1)", Range(0, 10, 1))
}

// checkStops calls seq with a yield function that returns false for the second
// value. After that, the iterator must not call it again.
func checkStops[T any](t *testing.T, name string, seq iter.Seq[T]) {
	t.Helper()
	calls := 0
	seq(func(T) bool {
		calls++
		return calls < 2
	})
	if calls != 2 {
		t.Errorf("%s called yield %d times, want 2, because the second call returned false", name, calls)
	}
}

// source hands out 1, 2, 3, …, n. It counts the values that it handed out in
// *given and sets *closed when it ends.
func source(n int, given *int, closed *bool) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer func() { *closed = true }()
		for i := 1; i <= n; i++ {
			*given++
			if !yield(i) {
				return
			}
		}
	}
}

func TestTakeWhile(t *testing.T) {
	var given int
	var closed bool
	got := slices.Collect(TakeWhile(source(1000, &given, &closed), func(n int) bool { return n < 4 }))
	if want := []int{1, 2, 3}; !slices.Equal(got, want) {
		t.Fatalf("while n < 4: got %v, want %v", got, want)
	}
	if given != 4 || !closed {
		t.Errorf("the source gave %d values, closed: %t; want 4, true", given, closed)
	}
	back := slices.Collect(TakeWhile(slices.Values([]int{1, 9, 2}), func(n int) bool { return n < 4 }))
	if want := []int{1}; !slices.Equal(back, want) {
		t.Errorf("[1 9 2] while n < 4: got %v, want %v", back, want)
	}
	checkStops(t, "TakeWhile", TakeWhile(source(5, &given, &closed), func(int) bool { return true }))
}

func TestFlatten(t *testing.T) {
	rows := [][]int{{1, 2}, {}, {3}, {4, 5}}
	if got, want := slices.Collect(Flatten(rows)), []int{1, 2, 3, 4, 5}; !slices.Equal(got, want) {
		t.Errorf("Flatten(%v) gives %v, want %v", rows, got, want)
	}
	checkStops(t, "Flatten", Flatten(rows))
}

func TestMerge(t *testing.T) {
	tests := []struct{ a, b, want []int }{
		{[]int{1, 4, 6}, []int{2, 3, 7}, []int{1, 2, 3, 4, 6, 7}},
		{[]int{1, 2}, nil, []int{1, 2}},
		{nil, []int{5}, []int{5}},
		{[]int{3, 3}, []int{3}, []int{3, 3, 3}},
	}
	for _, tc := range tests {
		got := slices.Collect(Merge(slices.Values(tc.a), slices.Values(tc.b)))
		if !slices.Equal(got, tc.want) {
			t.Errorf("Merge(%v, %v) gives %v, want %v", tc.a, tc.b, got, tc.want)
		}
	}

	var givenA, givenB int
	var closedA, closedB bool
	checkStops(t, "Merge", Merge(source(1000, &givenA, &closedA), source(1000, &givenB, &closedB)))
	if givenA+givenB > 4 {
		t.Errorf("for two results the sources gave %d values, want at most 4", givenA+givenB)
	}
	if !closedA || !closedB {
		t.Errorf("after a break the sources are closed: %t, %t, want true, true", closedA, closedB)
	}
}
