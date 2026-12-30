// Package dsa18 holds the Go templates of the DSA lesson "Intervals and sweep line".
//
// Lesson: 08-dsa/18_intervals_and_sweep_line.ipynb, section "In Go". Run: go test ./solutions/dsa_18...
package dsa18

import (
	"cmp"
	"container/heap"
	"slices"
	"sort"
)

// LeetCode 56, Merge Intervals: sort by start, then extend the last block or start a new one.
func merge(intervals [][]int) [][]int {
	slices.SortFunc(intervals, func(a, b []int) int { return cmp.Compare(a[0], b[0]) })
	var out [][]int
	for _, iv := range intervals {
		if len(out) > 0 && iv[0] <= out[len(out)-1][1] {
			last := out[len(out)-1] // shares memory with out
			last[1] = max(last[1], iv[1])
		} else {
			out = append(out, slices.Clone(iv))
		}
	}
	return out
}

// LeetCode 57, Insert Interval: copy what is before, absorb what overlaps, copy the rest.
func insert(intervals [][]int, newInterval []int) [][]int {
	start, end := newInterval[0], newInterval[1]
	var out [][]int
	i := 0
	for ; i < len(intervals) && intervals[i][1] < start; i++ {
		out = append(out, intervals[i])
	}
	for ; i < len(intervals) && intervals[i][0] <= end; i++ {
		start, end = min(start, intervals[i][0]), max(end, intervals[i][1])
	}
	out = append(out, []int{start, end})
	return append(out, intervals[i:]...)
}

// minHeap has the smallest number on top.
type minHeap struct{ sort.IntSlice }

func (h *minHeap) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *minHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}

// LeetCode 253, Meeting Rooms II: a min-heap of the end times, one for each room.
func minMeetingRooms(intervals [][]int) int {
	slices.SortFunc(intervals, func(a, b []int) int { return cmp.Compare(a[0], b[0]) })
	ends := &minHeap{}
	for _, iv := range intervals {
		if ends.Len() > 0 && ends.IntSlice[0] <= iv[0] {
			heap.Pop(ends) // the room that ends first is free: use it again
		}
		heap.Push(ends, iv[1])
	}
	return ends.Len()
}

// LeetCode 1094, Car Pooling: sweep over "passengers get in" and "passengers get out" events.
func carPooling(trips [][]int, capacity int) bool {
	type event struct{ place, change int }
	var events []event
	for _, t := range trips {
		passengers, from, to := t[0], t[1], t[2]
		events = append(events, event{from, passengers}, event{to, -passengers})
	}
	slices.SortFunc(events, func(a, b event) int {
		// by place, and at the same place those who get out come first
		return cmp.Or(cmp.Compare(a.place, b.place), cmp.Compare(a.change, b.change))
	})
	onBoard := 0
	for _, e := range events {
		onBoard += e.change
		if onBoard > capacity {
			return false
		}
	}
	return true
}

type building struct{ height, right int }

// tallest is a max-heap of buildings by height.
type tallest []building

func (t tallest) Len() int           { return len(t) }
func (t tallest) Less(i, j int) bool { return t[i].height > t[j].height }
func (t tallest) Swap(i, j int)      { t[i], t[j] = t[j], t[i] }
func (t *tallest) Push(x any)        { *t = append(*t, x.(building)) }
func (t *tallest) Pop() any {
	old := *t
	last := old[len(old)-1]
	*t = old[:len(old)-1]
	return last
}

// LeetCode 218, The Skyline Problem: visit every edge, keep the buildings that cover it in a max-heap.
func getSkyline(buildings [][]int) [][]int {
	var edges []int
	for _, b := range buildings {
		edges = append(edges, b[0], b[1])
	}
	slices.Sort(edges)
	edges = slices.Compact(edges)
	covering := &tallest{}
	var skyline [][]int
	next, last := 0, 0
	for _, x := range edges {
		for ; next < len(buildings) && buildings[next][0] <= x; next++ { // sorted by left edge
			heap.Push(covering, building{buildings[next][2], buildings[next][1]})
		}
		for covering.Len() > 0 && (*covering)[0].right <= x {
			heap.Pop(covering) // only the top matters, so remove it late
		}
		height := 0
		if covering.Len() > 0 {
			height = (*covering)[0].height
		}
		if height != last {
			skyline = append(skyline, []int{x, height})
			last = height
		}
	}
	return skyline
}
