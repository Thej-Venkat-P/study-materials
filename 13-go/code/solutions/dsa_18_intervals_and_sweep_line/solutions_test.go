package dsa18

import (
	"math/rand/v2"
	"reflect"
	"slices"
	"testing"
)

func TestMerge(t *testing.T) {
	tests := []struct{ in, want [][]int }{
		{[][]int{{8, 10}, {1, 3}, {2, 6}, {15, 18}}, [][]int{{1, 6}, {8, 10}, {15, 18}}},
		{[][]int{{4, 5}, {1, 4}}, [][]int{{1, 5}}}, // touching
		{[][]int{{1, 9}, {2, 3}}, [][]int{{1, 9}}}, // nested
		{[][]int{{5, 7}}, [][]int{{5, 7}}},
		{nil, nil},
	}
	for _, tc := range tests {
		in := slices.Clone(tc.in)
		if got := merge(in); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("merge(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

func TestInsert(t *testing.T) {
	tests := []struct {
		in   [][]int
		add  []int
		want [][]int
	}{
		{[][]int{{1, 2}, {3, 5}, {6, 7}, {8, 10}, {12, 16}}, []int{4, 8}, [][]int{{1, 2}, {3, 10}, {12, 16}}},
		{nil, []int{5, 7}, [][]int{{5, 7}}},
		{[][]int{{3, 5}}, []int{0, 1}, [][]int{{0, 1}, {3, 5}}},
		{[][]int{{1, 5}}, []int{6, 8}, [][]int{{1, 5}, {6, 8}}},
	}
	for _, tc := range tests {
		if got := insert(tc.in, tc.add); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("insert(%v, %v) = %v, want %v", tc.in, tc.add, got, tc.want)
		}
	}
}

func TestMinMeetingRooms(t *testing.T) {
	tests := []struct {
		in   [][]int
		want int
	}{
		{[][]int{{9, 12}, {9, 10}, {10, 13}, {11, 14}, {12, 15}, {13, 16}}, 3},
		{[][]int{{7, 10}, {2, 4}}, 1},
		{[][]int{{1, 5}, {5, 8}}, 1}, // touching: one room is enough
		{nil, 0},
	}
	for _, tc := range tests {
		if got := minMeetingRooms(slices.Clone(tc.in)); got != tc.want {
			t.Errorf("minMeetingRooms(%v) = %d, want %d", tc.in, got, tc.want)
		}
	}
}

func TestCarPooling(t *testing.T) {
	tests := []struct {
		trips    [][]int
		capacity int
		want     bool
	}{
		{[][]int{{2, 1, 5}, {3, 3, 7}}, 4, false},
		{[][]int{{2, 1, 5}, {3, 3, 7}}, 5, true},
		{[][]int{{2, 1, 5}, {3, 5, 7}}, 3, true}, // out before in
		{[][]int{{9, 0, 1}}, 4, false},
		{nil, 0, true},
	}
	for _, tc := range tests {
		if got := carPooling(tc.trips, tc.capacity); got != tc.want {
			t.Errorf("carPooling(%v, %d) = %v, want %v", tc.trips, tc.capacity, got, tc.want)
		}
	}
}

func TestGetSkyline(t *testing.T) {
	tests := []struct{ in, want [][]int }{
		{
			[][]int{{1, 5, 4}, {3, 8, 7}, {6, 10, 5}, {12, 15, 6}, {13, 17, 3}, {15, 18, 6}},
			[][]int{{1, 4}, {3, 7}, {8, 5}, {10, 0}, {12, 6}, {18, 0}},
		},
		{[][]int{{0, 9, 2}, {2, 4, 5}}, [][]int{{0, 2}, {2, 5}, {4, 2}, {9, 0}}},
		{[][]int{{2, 3, 1}}, [][]int{{2, 1}, {3, 0}}},
		{nil, nil},
	}
	for _, tc := range tests {
		if got := getSkyline(tc.in); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("getSkyline(%v) = %v, want %v", tc.in, got, tc.want)
		}
	}
}

// The simple versions count, for every point in time, how many intervals cover it.
func TestSweepRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		var intervals [][]int
		var covered, rooms [20]int
		for range rng.IntN(7) {
			start := rng.IntN(15)
			end := start + 1 + rng.IntN(5)
			intervals = append(intervals, []int{start, end})
			for x := 2 * start; x <= 2*end; x += 2 {
				covered[x/2] = 1
			}
			for x := start; x < end; x++ {
				rooms[x]++
			}
		}
		if got := minMeetingRooms(slices.Clone(intervals)); got != slices.Max(rooms[:]) {
			t.Fatalf("minMeetingRooms(%v) = %d, want %d", intervals, got, slices.Max(rooms[:]))
		}
		merged := merge(slices.Clone(intervals))
		for x := range 20 {
			inside := slices.ContainsFunc(merged, func(iv []int) bool { return iv[0] <= x && x <= iv[1] })
			if inside != (covered[x] == 1) {
				t.Fatalf("merge(%v) = %v, wrong at %d", intervals, merged, x)
			}
		}
		for i := 1; i < len(merged); i++ {
			if merged[i][0] <= merged[i-1][1] {
				t.Fatalf("merge(%v) = %v still overlaps", intervals, merged)
			}
		}
	}
}
