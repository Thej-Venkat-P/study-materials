// Package d10 holds the exercises for "Graphs and union-find".
// Replace the lines marked TODO with your solution, then run
//
//	go test ./exercises/d10...
//
// All functions have the signatures of LeetCode.
package d10

// numIslands counts the groups of '1' cells that touch each other up, down, left or right.
// It may change the grid. (LeetCode 200)
func numIslands(grid [][]byte) int {
	return 0 // TODO: exercise 1
}

// updateMatrix returns for every cell the number of moves to the nearest 0. (LeetCode 542)
func updateMatrix(mat [][]int) [][]int {
	return nil // TODO: exercise 2
}

// canFinish says whether all courses can be taken. A pair [a, b] means: b comes before a.
// (LeetCode 207) This code has a bug.
func canFinish(numCourses int, prerequisites [][]int) bool { // TODO: exercise 3, find the bug and repair it
	needs := make([][]int, numCourses)
	for _, p := range prerequisites {
		needs[p[0]] = append(needs[p[0]], p[1])
	}
	seen := make([]bool, numCourses)
	var visit func(course int) bool
	visit = func(course int) bool {
		if seen[course] {
			return false // we have been here: a cycle
		}
		seen[course] = true
		for _, other := range needs[course] {
			if !visit(other) {
				return false
			}
		}
		return true
	}
	for course := range numCourses {
		if !seen[course] && !visit(course) {
			return false
		}
	}
	return true
}

// networkDelayTime returns the time until a signal from node k has reached all n nodes, or -1.
// Nodes have the numbers 1 to n; times holds [from, to, time]. (LeetCode 743)
func networkDelayTime(times [][]int, n int, k int) int {
	return 0 // TODO: exercise 4
}

// findRedundantConnection returns the last edge that closes a cycle. Nodes have the
// numbers 1 to len(edges). (LeetCode 684)
func findRedundantConnection(edges [][]int) []int {
	return nil // TODO: exercise 5
}

// ladderLength returns the number of words on the shortest way from beginWord to endWord,
// both included, or 0. Each step changes one letter, and every word after beginWord must
// be in wordList. (LeetCode 127)
func ladderLength(beginWord string, endWord string, wordList []string) int {
	return 0 // TODO: exercise 6
}
