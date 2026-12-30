// Package d11 holds the reference solutions for "Advanced structures".
package d11

// countBits returns for every number from 0 to n how many ones it has in binary. (LeetCode 338)
func countBits(n int) []int {
	ones := make([]int, n+1)
	for i := 1; i <= n; i++ {
		ones[i] = ones[i&(i-1)] + 1 // i without its lowest one is smaller, so it's done already
	}
	return ones
}

// matrixBlockSum returns for every cell the sum of all cells that are at most k rows and
// at most k columns away. (LeetCode 1314)
func matrixBlockSum(mat [][]int, k int) [][]int {
	rows, cols := len(mat), len(mat[0])
	s := make([][]int, rows+1)
	s[0] = make([]int, cols+1)
	for r, line := range mat {
		s[r+1] = make([]int, cols+1)
		for c, v := range line {
			s[r+1][c+1] = v + s[r][c+1] + s[r+1][c] - s[r][c]
		}
	}
	out := make([][]int, rows)
	for r := range out {
		out[r] = make([]int, cols)
		r1, r2 := max(r-k, 0), min(r+k+1, rows)
		for c := range out[r] {
			c1, c2 := max(c-k, 0), min(c+k+1, cols)
			out[r][c] = s[r2][c2] - s[r1][c2] - s[r2][c1] + s[r1][c1]
		}
	}
	return out
}

// minDistance returns the number of steps that turn word1 into word2. One step inserts,
// deletes or replaces a letter. (LeetCode 72)
func minDistance(word1 string, word2 string) int {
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
		prev, cur = cur, prev // two rows, and they change roles
	}
	return prev[len(word2)]
}

// countSmaller returns for every number how many smaller numbers stand to the right
// of it. The numbers are between -10,000 and 10,000. (LeetCode 315)
func countSmaller(nums []int) []int {
	const offset = 10_000
	tree := make([]int, 2*offset+2) // a Fenwick tree: how often we have seen each number
	out := make([]int, len(nums))
	for i := len(nums) - 1; i >= 0; i-- {
		place := nums[i] + offset // smaller numbers have the places 0 to place-1
		for n := place; n > 0; n -= n & -n {
			out[i] += tree[n]
		}
		for n := place + 1; n < len(tree); n += n & -n {
			tree[n]++
		}
	}
	return out
}
