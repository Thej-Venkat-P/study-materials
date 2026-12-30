// Package b04 holds the exercises for "Arrays, slices and maps".
// Replace each "return nil" with your solution, then run
//
//	go test ./exercises/b04...
package b04

// Without returns a new slice with all values of s except s[i]. It doesn't change s.
func Without(s []int, i int) []int {
	return nil // TODO: exercise 1
}

// WordCount counts the words of text. Upper and lower case count as the same word.
func WordCount(text string) map[string]int {
	return nil // TODO: exercise 2
}

// Chunk cuts s into pieces of n values; the last piece may be shorter.
// An append to one piece must not change another piece.
func Chunk(s []int, n int) [][]int {
	return nil // TODO: exercise 3
}

// DropZeros removes all zeros from s, in the same array and without a new allocation.
func DropZeros(s []int) []int {
	return nil // TODO: exercise 4
}

// TopK returns the k words with the highest counts. Equal counts come in alphabetical order.
func TopK(counts map[string]int, k int) []string {
	return nil // TODO: exercise 5
}

// Subsets returns all subsets of nums. This code has a bug.
func Subsets(nums []int) [][]int { // TODO: exercise 6, find the bug and repair it
	var out [][]int
	var path []int
	var walk func(i int)
	walk = func(i int) {
		if i == len(nums) {
			out = append(out, path)
			return
		}
		walk(i + 1)
		path = append(path, nums[i])
		walk(i + 1)
		path = path[:len(path)-1]
	}
	walk(0)
	return out
}
