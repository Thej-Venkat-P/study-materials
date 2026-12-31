package a01

import (
	"runtime"
	"slices"
	"testing"
	"weak"
)

func TestNextGC(t *testing.T) {
	tests := []struct {
		name                     string
		live, roots, gogc, limit int
		want                     int
	}{
		{"default", 50, 0, 100, 0, 100},
		{"with roots", 8, 2, 100, 0, 18},
		{"GOGC=50", 8, 2, 50, 0, 13},
		{"GOGC=200", 100, 0, 200, 0, 300},
		{"limit is far away", 50, 0, 100, 400, 100},
		{"limit is close", 300, 0, 100, 400, 400},
		{"only the limit", 50, 0, -1, 400, 400},
		{"neither", 50, 0, -1, 0, -1},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if got := NextGC(tc.live, tc.roots, tc.gogc, tc.limit); got != tc.want {
				t.Errorf("NextGC(live %d, roots %d, GOGC %d, limit %d) = %d, want %d",
					tc.live, tc.roots, tc.gogc, tc.limit, got, tc.want)
			}
		})
	}
}

func TestMaxProcs(t *testing.T) {
	tests := []struct {
		cpus  int
		limit float64
		want  int
	}{
		{12, 0, 12},
		{64, 4, 4},
		{64, 2.5, 3},
		{64, 0.5, 2}, // never below 2 because of a limit
		{4, 16, 4},
		{1, 0.5, 1},
	}
	for _, tc := range tests {
		if got := MaxProcs(tc.cpus, tc.limit); got != tc.want {
			t.Errorf("MaxProcs(%d CPUs, limit %v) = %d, want %d", tc.cpus, tc.limit, got, tc.want)
		}
	}
}

func TestSweep(t *testing.T) {
	heap := map[string][]string{
		"config": {"hosts"},
		"hosts":  nil,
		"list":   {"first"},
		"first":  {"second"},
		"second": {"first"}, // a cycle that is in use
		"left":   {"right"},
		"right":  {"left"}, // a cycle that nobody can reach
		"old":    {"hosts"},
	}
	got := Sweep(heap, []string{"config", "list"})
	if want := []string{"left", "old", "right"}; !slices.Equal(got, want) {
		t.Errorf("Sweep(roots config, list) = %v, want %v", got, want)
	}
	if got := Sweep(heap, nil); len(got) != len(heap) {
		t.Errorf("without roots everything is garbage, but Sweep frees only %v", got)
	}
}

func TestStackForgets(t *testing.T) {
	type large struct{ _ [1 << 20]byte }
	var s Stack[*large]
	watch := func() weak.Pointer[large] { // its own function, so that no variable keeps v
		v := &large{}
		s.Push(v)
		if got, ok := s.Pop(); !ok || got != v {
			t.Fatal("Pop doesn't return what Push has stored")
		}
		return weak.Make(v)
	}()
	runtime.GC()
	if watch.Value() != nil {
		t.Error("the value is still in memory after Pop and a collection")
	}
	runtime.KeepAlive(&s)
	if _, ok := s.Pop(); ok {
		t.Error("Pop on an empty stack must return false")
	}
}

func TestTicks(t *testing.T) {
	tests := []struct {
		name   string
		queues [][]int
		want   int
	}{
		{"no jobs", [][]int{{}, {}}, 0},
		{"one processor", [][]int{{2, 1, 3}}, 6},
		{"nothing to steal", [][]int{{5}, {1}}, 5},
		{"spread out", [][]int{{1, 1, 1, 1, 1, 1, 1, 1}, {}, {}, {}}, 2},
		{"steal twice", [][]int{{4, 1, 1, 1, 1}, {}}, 4},
		{"three processors", [][]int{{3, 3, 1}, {2}, {}}, 3},
		{"bad luck", [][]int{{1, 1, 6}, {}}, 7},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if got := Ticks(tc.queues); got != tc.want {
				t.Errorf("Ticks(%v) = %d, want %d", tc.queues, got, tc.want)
			}
		})
	}
	input := [][]int{{1, 2, 3}, {}}
	Ticks(input)
	if !slices.Equal(input[0], []int{1, 2, 3}) {
		t.Errorf("the input changed to %v", input)
	}
}
