package dsa14

import (
	"math/rand/v2"
	"reflect"
	"slices"
	"testing"
)

func TestValidPath(t *testing.T) {
	tests := []struct {
		n        int
		edges    [][]int
		from, to int
		want     bool
	}{
		{3, [][]int{{0, 1}, {1, 2}, {2, 0}}, 0, 2, true},
		{6, [][]int{{0, 1}, {0, 2}, {3, 5}, {5, 4}, {4, 3}}, 0, 5, false},
		{1, nil, 0, 0, true},
	}
	for _, tc := range tests {
		if got := validPath(tc.n, tc.edges, tc.from, tc.to); got != tc.want {
			t.Errorf("validPath(%d, %v, %d, %d) = %v, want %v", tc.n, tc.edges, tc.from, tc.to, got, tc.want)
		}
	}
}

func TestNumIslands(t *testing.T) {
	tests := []struct {
		rows []string
		want int
	}{
		{[]string{"11110", "11010", "11000", "00000"}, 1},
		{[]string{"11000", "11000", "00100", "00011"}, 3},
		{[]string{"0"}, 0},
		{[]string{"101", "010", "101"}, 5}, // diagonals don't join
		{nil, 0},
	}
	for _, tc := range tests {
		var grid [][]byte
		for _, r := range tc.rows {
			grid = append(grid, []byte(r))
		}
		if got := numIslands(grid); got != tc.want {
			t.Errorf("numIslands(%q) = %d, want %d", tc.rows, got, tc.want)
		}
	}
}

func TestFloodFill(t *testing.T) {
	got := floodFill([][]int{{1, 1, 1}, {1, 1, 0}, {1, 0, 1}}, 1, 1, 2)
	if want := [][]int{{2, 2, 2}, {2, 2, 0}, {2, 0, 1}}; !reflect.DeepEqual(got, want) {
		t.Errorf("floodFill = %v, want %v", got, want)
	}
	got = floodFill([][]int{{0, 0, 0}, {0, 0, 0}}, 0, 0, 0) // same colour: unchanged
	if want := [][]int{{0, 0, 0}, {0, 0, 0}}; !reflect.DeepEqual(got, want) {
		t.Errorf("same colour: got %v, want %v", got, want)
	}
}

func TestOrangesRotting(t *testing.T) {
	tests := []struct {
		grid [][]int
		want int
	}{
		{[][]int{{2, 1, 1}, {1, 1, 0}, {0, 1, 1}}, 4},
		{[][]int{{2, 1, 1}, {0, 1, 1}, {1, 0, 1}}, -1},
		{[][]int{{0, 2}}, 0},
		{[][]int{{0}}, 0},
		{[][]int{{1}}, -1},
	}
	for _, tc := range tests {
		var grid [][]int
		for _, r := range tc.grid {
			grid = append(grid, slices.Clone(r))
		}
		if got := orangesRotting(grid); got != tc.want {
			t.Errorf("orangesRotting(%v) = %d, want %d", tc.grid, got, tc.want)
		}
	}
}

func TestUpdateMatrix(t *testing.T) {
	tests := []struct{ mat, want [][]int }{
		{[][]int{{0, 0, 0}, {0, 1, 0}, {1, 1, 1}}, [][]int{{0, 0, 0}, {0, 1, 0}, {1, 2, 1}}},
		{[][]int{{1, 1, 1}, {1, 1, 1}, {1, 1, 0}}, [][]int{{4, 3, 2}, {3, 2, 1}, {2, 1, 0}}},
		{[][]int{{0}}, [][]int{{0}}},
	}
	for _, tc := range tests {
		if got := updateMatrix(tc.mat); !reflect.DeepEqual(got, tc.want) {
			t.Errorf("updateMatrix(%v) = %v, want %v", tc.mat, got, tc.want)
		}
	}
}

func TestIsBipartite(t *testing.T) {
	tests := []struct {
		graph [][]int
		want  bool
	}{
		{[][]int{{1, 3}, {0, 2}, {1, 3}, {0, 2}}, true},
		{[][]int{{1, 2, 3}, {0, 2}, {0, 1, 3}, {0, 2}}, false},
		{[][]int{{1}, {0}, {3, 4}, {2, 4}, {2, 3}}, false}, // the second part is a triangle
		{[][]int{{}, {}}, true},
		{nil, true},
	}
	for _, tc := range tests {
		if got := isBipartite(tc.graph); got != tc.want {
			t.Errorf("isBipartite(%v) = %v, want %v", tc.graph, got, tc.want)
		}
	}
}

// The simple version relaxes every cell again and again until nothing changes.
func TestUpdateMatrixRandom(t *testing.T) {
	rng := rand.New(rand.NewPCG(1, 2))
	for range 500 {
		rows, cols := 1+rng.IntN(5), 1+rng.IntN(5)
		mat, want := make([][]int, rows), make([][]int, rows)
		for r := range rows {
			mat[r], want[r] = make([]int, cols), make([]int, cols)
			for c := range cols {
				mat[r][c] = rng.IntN(2)
			}
		}
		mat[rng.IntN(rows)][rng.IntN(cols)] = 0 // LeetCode promises at least one 0
		for r := range rows {
			for c := range cols {
				want[r][c] = mat[r][c] * (rows + cols)
			}
		}
		for range rows * cols {
			for r := range rows {
				for c := range cols {
					for _, d := range directions {
						if inside(want, r+d.row, c+d.col) {
							want[r][c] = min(want[r][c], want[r+d.row][c+d.col]+1)
						}
					}
				}
			}
		}
		if got := updateMatrix(mat); !reflect.DeepEqual(got, want) {
			t.Fatalf("updateMatrix(%v) = %v, want %v", mat, got, want)
		}
	}
}
