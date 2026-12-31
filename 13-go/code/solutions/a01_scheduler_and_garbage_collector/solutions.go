// Package a01 holds the solutions for "Scheduler and garbage collector".
package a01

import (
	"math"
	"slices"
)

// NextGC returns the heap size in MB at which the next collection should be finished.
//
//   - liveMB is in use after the last collection, rootsMB are the stacks and global variables.
//   - gogc is the value of GOGC, and -1 means GOGC=off.
//   - limitMB is GOMEMLIMIT, and 0 means no limit. To keep it simple, only the heap counts.
//
// If there is neither GOGC nor a limit, the answer is -1: never.
func NextGC(liveMB, rootsMB, gogc, limitMB int) int {
	goal := -1
	if gogc >= 0 {
		goal = liveMB + (liveMB+rootsMB)*gogc/100
	}
	if limitMB > 0 && (goal < 0 || goal > limitMB) {
		goal = limitMB
	}
	return goal
}

// MaxProcs returns the default for GOMAXPROCS on a machine with the given number of processors.
// limit is the CPU limit of the container, for example 2.5, and 0 means no limit.
func MaxProcs(cpus int, limit float64) int {
	if limit <= 0 {
		return cpus
	}
	return min(cpus, max(2, int(math.Ceil(limit))))
}

// Sweep returns the names of all objects that the collector frees, sorted.
// heap maps every object to the objects that it points to.
func Sweep(heap map[string][]string, roots []string) []string {
	marked := map[string]bool{}
	work := slices.Clone(roots)
	for len(work) > 0 {
		name := work[len(work)-1]
		work = work[:len(work)-1]
		if marked[name] {
			continue
		}
		marked[name] = true
		work = append(work, heap[name]...)
	}
	var free []string
	for name := range heap {
		if !marked[name] {
			free = append(free, name)
		}
	}
	slices.Sort(free)
	return free
}

// Stack is a stack of any type. Its zero value is ready to use.
type Stack[T any] struct {
	items []T
}

// Push puts v on top.
func (s *Stack[T]) Push(v T) { s.items = append(s.items, v) }

// Pop removes the top value and returns it, or false if the stack is empty.
func (s *Stack[T]) Pop() (T, bool) {
	var zero T
	if len(s.items) == 0 {
		return zero, false
	}
	last := len(s.items) - 1
	top := s.items[last]
	s.items[last] = zero // or the array keeps the value alive
	s.items = s.items[:last]
	return top, true
}

// Ticks plays the scheduler and returns how many ticks it needs for all jobs.
//
// queues[p] holds the jobs of processor p: for each job, the number of ticks that it takes.
// In every tick the processors have their turn in the order 0, 1, 2, …
//
//  1. A processor without a current job takes the first one of its queue.
//  2. If its queue is empty, it first steals half of the waiting jobs, rounded up, from the front
//     of the longest queue. Of two equally long queues it takes the one with the lower number.
//  3. Then it works one tick on its job. If there's nothing to steal, it stays idle.
func Ticks(queues [][]int) int {
	waiting := make([][]int, len(queues))
	for p, q := range queues {
		waiting[p] = slices.Clone(q)
	}
	left := make([]int, len(queues)) // ticks left of the current job
	for tick := 0; ; tick++ {
		busy := false
		for p := range waiting {
			if left[p] == 0 {
				if len(waiting[p]) == 0 {
					steal(waiting, p)
				}
				if len(waiting[p]) == 0 {
					continue
				}
				left[p], waiting[p] = waiting[p][0], waiting[p][1:]
			}
			left[p]--
			busy = true
		}
		if !busy {
			return tick
		}
	}
}

// steal moves half of the longest queue to processor p.
func steal(waiting [][]int, p int) {
	victim := 0
	for q := range waiting {
		if len(waiting[q]) > len(waiting[victim]) {
			victim = q
		}
	}
	n := (len(waiting[victim]) + 1) / 2
	waiting[p] = slices.Clone(waiting[victim][:n])
	waiting[victim] = waiting[victim][n:]
}
