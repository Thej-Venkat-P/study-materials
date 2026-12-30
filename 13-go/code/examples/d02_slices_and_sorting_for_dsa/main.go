// Slices and sorting for DSA: a runnable tour of the lesson.
//
//	go run ./examples/d02...
//	go test -bench . ./examples/d02...   (the timings of sections 2, 4 and 5)
package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

func main() {
	sharing()
	removing()
	readAndWrite()
	sorting()
	sortTraps()
	grids()
	twoPointers()
	windows()
}

func median(nums []int) int {
	slices.Sort(nums) // sorts the caller's slice too
	return nums[len(nums)/2]
}

func sharing() {
	fmt.Println("== 1. shared memory in DSA code ==")
	nums := []int{9, 1, 8, 2, 7}
	fmt.Println(median(slices.Clone(nums)), nums)
	fmt.Println(median(nums), nums)

	row := make([]int, 3)
	bad := [][]int{row, row} // the same row twice
	bad[0][0] = 5
	good := make([][]int, 2)
	for r := range good {
		good[r] = make([]int, 3) // a new row each time
	}
	good[0][0] = 5
	fmt.Println(bad, good)
}

func removing() {
	fmt.Println("\n== 2. removing values ==")
	s := []int{10, 20, 30, 40, 50}
	s = s[:len(s)-1] // the last value: O(1)
	fmt.Println(s)
	s = slices.Delete(s, 1, 2) // s[1], keeps the order: O(n)
	fmt.Println(s)
	s = []int{10, 20, 30, 40, 50}
	s[1] = s[len(s)-1] // s[1], the last value fills the gap: O(1)
	s = s[:len(s)-1]
	fmt.Println(s)
}

// LeetCode 26, Remove Duplicates from Sorted Array.
func removeDuplicates(nums []int) int {
	write := 0
	for _, v := range nums {
		if write == 0 || v != nums[write-1] {
			nums[write] = v
			write++
		}
	}
	return write
}

func readAndWrite() {
	fmt.Println("\n== 3. one index reads, one writes ==")
	nums := []int{1, 1, 2, 2, 2, 5, 7, 7}
	k := removeDuplicates(nums)
	fmt.Println(k, nums[:k], nums)
}

type player struct {
	name   string
	points int
}

func sorting() {
	fmt.Println("\n== 4. sorting ==")
	nums := []int{5, 2, 8, 1}
	slices.Sort(nums)
	fmt.Println(nums)
	slices.SortFunc(nums, func(a, b int) int { return cmp.Compare(b, a) }) // descending
	fmt.Println(nums)

	players := []player{{"Mia", 7}, {"Ben", 9}, {"Ada", 7}, {"Tom", 3}}
	byPoints := slices.Clone(players)
	slices.SortStableFunc(byPoints, func(a, b player) int { return cmp.Compare(b.points, a.points) })
	fmt.Println(byPoints)
	slices.SortFunc(players, func(a, b player) int {
		return cmp.Or(cmp.Compare(b.points, a.points), cmp.Compare(a.name, b.name))
	})
	fmt.Println(players)

	heights := []int{180, 165, 172}
	order := []int{0, 1, 2} // sort the indexes, leave the data alone
	slices.SortFunc(order, func(i, j int) int { return cmp.Compare(heights[i], heights[j]) })
	fmt.Println(order, heights)
}

func sortTraps() {
	fmt.Println("\n== 5. a - b as comparison ==")
	nums := []int{1, math.MinInt, 5}
	slices.SortFunc(nums, func(a, b int) int { return a - b }) // overflows
	fmt.Println(slices.IsSorted(nums))
	slices.Sort(nums)
	fmt.Println(slices.IsSorted(nums))
}

func grids() {
	fmt.Println("\n== 6. grids ==")
	grid := [][]int{
		{1, 2, 3},
		{4, 5, 6},
	}
	rows, cols := len(grid), len(grid[0])
	dirs := [4][2]int{{-1, 0}, {0, 1}, {1, 0}, {0, -1}} // up, right, down, left
	for _, d := range dirs {
		r, c := 0+d[0], 2+d[1] // the neighbours of row 0, column 2
		if r >= 0 && r < rows && c >= 0 && c < cols {
			fmt.Print(grid[r][c], " ")
		}
	}
	fmt.Println()

	flat := make([]int, 0, rows*cols)
	for _, row := range grid {
		flat = append(flat, row...)
	}
	fmt.Println(flat, flat[1*cols+2]) // row 1, column 2

	shallow := slices.Clone(grid) // copies the headers of the rows only
	shallow[0][0] = 99
	fmt.Println(grid[0][0])
}

// LeetCode 167, Two Sum II - Input Array Is Sorted.
func twoSum(numbers []int, target int) []int {
	left, right := 0, len(numbers)-1
	for left < right {
		sum := numbers[left] + numbers[right]
		switch {
		case sum == target:
			return []int{left + 1, right + 1} // LeetCode counts from 1 here
		case sum < target:
			left++
		default:
			right--
		}
	}
	return nil
}

func twoPointers() {
	fmt.Println("\n== 7. two pointers ==")
	fmt.Println(twoSum([]int{1, 3, 4, 6, 8, 11}, 10))
	fmt.Println(twoSum([]int{1, 3, 4, 6, 8, 11}, 100))
}

// LeetCode 643, Maximum Average Subarray I.
func findMaxAverage(nums []int, k int) float64 {
	sum := 0
	for _, v := range nums[:k] {
		sum += v
	}
	best := sum
	for i := k; i < len(nums); i++ {
		sum += nums[i] - nums[i-k] // one value comes in, one goes out
		best = max(best, sum)
	}
	return float64(best) / float64(k)
}

// LeetCode 1004, Max Consecutive Ones III.
func longestOnes(nums []int, k int) int {
	zeros, left, best := 0, 0, 0
	for right, v := range nums {
		if v == 0 {
			zeros++
		}
		for zeros > k { // too many zeros: move the left end
			if nums[left] == 0 {
				zeros--
			}
			left++
		}
		best = max(best, right-left+1)
	}
	return best
}

func windows() {
	fmt.Println("\n== 8. sliding windows ==")
	fmt.Println(findMaxAverage([]int{1, 12, -5, -6, 50, 3}, 4))
	fmt.Println(longestOnes([]int{1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0}, 2))
}
