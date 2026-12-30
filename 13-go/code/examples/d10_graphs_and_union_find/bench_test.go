package main

import "testing"

const side = 500

// Every benchmark visits all cells of an empty grid with 500 x 500 cells, breadth first.
// The only difference is how it remembers the cells that it has seen.

func flood(b *testing.B, seen func(cell) bool) {
	queue := []cell{{0, 0}}
	seen(cell{0, 0})
	for i := 0; i < len(queue); i++ {
		for _, d := range directions {
			next := cell{queue[i].row + d.row, queue[i].col + d.col}
			if next.row >= 0 && next.row < side && next.col >= 0 && next.col < side && !seen(next) {
				queue = append(queue, next)
			}
		}
	}
	if len(queue) != side*side {
		b.Fatal(len(queue))
	}
}

func BenchmarkSeenMap(b *testing.B) {
	for b.Loop() {
		m := map[cell]bool{}
		flood(b, func(c cell) bool {
			if m[c] {
				return true
			}
			m[c] = true
			return false
		})
	}
}

func BenchmarkSeenGrid(b *testing.B) {
	for b.Loop() {
		s := make([][]bool, side)
		for i := range s {
			s[i] = make([]bool, side)
		}
		flood(b, func(c cell) bool {
			was := s[c.row][c.col]
			s[c.row][c.col] = true
			return was
		})
	}
}

func BenchmarkSeenFlat(b *testing.B) {
	for b.Loop() {
		s := make([]bool, side*side)
		flood(b, func(c cell) bool {
			was := s[c.row*side+c.col]
			s[c.row*side+c.col] = true
			return was
		})
	}
}
