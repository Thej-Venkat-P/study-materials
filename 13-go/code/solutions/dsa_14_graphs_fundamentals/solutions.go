// Package dsa14 holds the Go templates of the DSA lesson "Graphs fundamentals".
//
// Lesson: 08-dsa/14_graphs_fundamentals.ipynb, section "In Go". Run: go test ./solutions/dsa_14...
package dsa14

type cell struct{ row, col int }

var directions = [4]cell{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}

// inside says whether (row, col) is a cell of the grid.
func inside(grid [][]int, row, col int) bool {
	return row >= 0 && row < len(grid) && col >= 0 && col < len(grid[row])
}

// LeetCode 1971, Find if Path Exists in Graph: an adjacency list and a breadth-first search.
func validPath(n int, edges [][]int, source int, destination int) bool {
	graph := make([][]int, n)
	for _, e := range edges {
		graph[e[0]] = append(graph[e[0]], e[1]) // undirected: add both directions
		graph[e[1]] = append(graph[e[1]], e[0])
	}
	seen := make([]bool, n)
	seen[source] = true // mark when appended, not when taken out
	for queue := []int{source}; len(queue) > 0; queue = queue[1:] {
		node := queue[0]
		if node == destination {
			return true
		}
		for _, next := range graph[node] {
			if !seen[next] {
				seen[next] = true
				queue = append(queue, next)
			}
		}
	}
	return false
}

// LeetCode 200, Number of Islands: count the islands and sink each one with a depth-first search.
func numIslands(grid [][]byte) int {
	var sink func(row, col int) // declared first, so that the closure can call itself
	sink = func(row, col int) {
		if row < 0 || row == len(grid) || col < 0 || col == len(grid[0]) || grid[row][col] != '1' {
			return
		}
		grid[row][col] = '0' // the grid itself is the visited mark
		for _, d := range directions {
			sink(row+d.row, col+d.col)
		}
	}
	count := 0
	for row := range grid {
		for col := range grid[row] {
			if grid[row][col] == '1' {
				count++
				sink(row, col)
			}
		}
	}
	return count
}

// LeetCode 733, Flood Fill: recolour the region that is connected to (sr, sc).
func floodFill(image [][]int, sr int, sc int, color int) [][]int {
	old := image[sr][sc]
	if old == color {
		return image // without this check the fill never ends
	}
	var fill func(row, col int)
	fill = func(row, col int) {
		if !inside(image, row, col) || image[row][col] != old {
			return
		}
		image[row][col] = color
		for _, d := range directions {
			fill(row+d.row, col+d.col)
		}
	}
	fill(sr, sc)
	return image
}

// LeetCode 994, Rotting Oranges: a search from all rotten oranges at once, one level per minute.
func orangesRotting(grid [][]int) int {
	var queue []cell
	fresh := 0
	for row := range grid {
		for col, v := range grid[row] {
			switch v {
			case 1:
				fresh++
			case 2:
				queue = append(queue, cell{row, col})
			}
		}
	}
	minutes := 0
	for ; fresh > 0 && len(queue) > 0; minutes++ {
		var next []cell // the oranges that rot in this minute
		for _, c := range queue {
			for _, d := range directions {
				row, col := c.row+d.row, c.col+d.col
				if inside(grid, row, col) && grid[row][col] == 1 {
					grid[row][col] = 2
					fresh--
					next = append(next, cell{row, col})
				}
			}
		}
		queue = next
	}
	if fresh > 0 {
		return -1
	}
	return minutes
}

// LeetCode 542, 01 Matrix: the distance from every cell to the nearest 0, from all zeros at once.
func updateMatrix(mat [][]int) [][]int {
	dist := make([][]int, len(mat))
	var queue []cell
	for row := range mat {
		dist[row] = make([]int, len(mat[row]))
		for col, v := range mat[row] {
			if v == 0 {
				queue = append(queue, cell{row, col})
			} else {
				dist[row][col] = -1 // not reached yet
			}
		}
	}
	for ; len(queue) > 0; queue = queue[1:] {
		c := queue[0]
		for _, d := range directions {
			row, col := c.row+d.row, c.col+d.col
			if inside(dist, row, col) && dist[row][col] == -1 {
				dist[row][col] = dist[c.row][c.col] + 1
				queue = append(queue, cell{row, col})
			}
		}
	}
	return dist
}

// LeetCode 785, Is Graph Bipartite?: two colours, and no edge inside one colour.
func isBipartite(graph [][]int) bool {
	colour := make([]int, len(graph)) // 0 = none yet, else 1 or -1
	var paint func(node, c int) bool
	paint = func(node, c int) bool {
		if colour[node] != 0 {
			return colour[node] == c
		}
		colour[node] = c
		for _, next := range graph[node] {
			if !paint(next, -c) {
				return false
			}
		}
		return true
	}
	for node := range graph { // the graph may have several parts
		if colour[node] == 0 && !paint(node, 1) {
			return false
		}
	}
	return true
}
