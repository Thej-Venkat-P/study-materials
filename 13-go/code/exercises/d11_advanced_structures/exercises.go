// Package d11 holds the exercises for "Advanced structures".
// Replace the lines marked TODO with your solution, then run
//
//	go test ./exercises/d11...
//
// All functions have the signatures of LeetCode.
package d11

// countBits returns for every number from 0 to n how many ones it has in binary. (LeetCode 338)
func countBits(n int) []int {
	return nil // TODO: exercise 1
}

// matrixBlockSum returns for every cell the sum of all cells that are at most k rows and
// at most k columns away. (LeetCode 1314)
func matrixBlockSum(mat [][]int, k int) [][]int {
	return nil // TODO: exercise 2
}

// minDistance returns the number of steps that turn word1 into word2. One step inserts,
// deletes or replaces a letter. (LeetCode 72) This code has a bug.
func minDistance(word1 string, word2 string) int { // TODO: exercise 3, find the bug and repair it
	prev, cur := make([]int, len(word2)+1), make([]int, len(word2)+1)
	for j := range prev {
		prev[j] = j
	}
	for i := range len(word1) {
		cur[0] = i + 1
		for j := range len(word2) {
			if word1[i] == word2[j] {
				cur[j+1] = prev[j]
			} else {
				cur[j+1] = 1 + min(prev[j], prev[j+1], cur[j])
			}
		}
		prev = cur
	}
	return prev[len(word2)]
}

// countSmaller returns for every number how many smaller numbers stand to the right
// of it. The numbers are between -10,000 and 10,000. (LeetCode 315)
func countSmaller(nums []int) []int {
	return nil // TODO: exercise 4
}
