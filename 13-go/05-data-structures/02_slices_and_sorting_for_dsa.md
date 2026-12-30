# Slices and sorting for DSA — remove, sort, walk grids and slide windows

**13 · Go › Data structures · Lesson 02** · ~80 min · Level: Core · Prerequisites: [Complexity and DSA in Go](01_complexity_and_dsa_in_go.md), [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md), [Two pointers](../../08-dsa/04_two_pointers.ipynb), [Sliding window](../../08-dsa/05_sliding_window.ipynb) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d02...`
> **Check your exercises:** `go test ./exercises/d02...`, one exercise only: `go test ./exercises/d02... -run TestMerge` · solutions in `code/solutions/d02_slices_and_sorting_for_dsa/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Spot the three places where shared memory breaks a DSA solution.
- Remove values in O(1) or O(n), and choose the right way.
- Rewrite a slice in place with a read index and a write index.
- Sort by any rule: descending, by several keys, stable, or the indexes instead of the values.
- Create, copy and walk grids.
- Write two pointers and sliding windows in Go without off-by-one errors.

## Big picture

Most array problems are solved with one of four moves: sort it, walk it with two indexes, slide a window over it, or rewrite it in place. The ideas are the same in every language, and [`08-dsa`](../../08-dsa/README.md) teaches them with pictures. This lesson shows how each move looks in Go and where Go behaves in its own way.

[Lesson 04 of the basics](../01-basics/04_arrays_slices_and_maps.md) compared a slice to a note about a long whiteboard: the note is copied, the whiteboard isn't. In DSA code you use this on purpose. Moving the borders of a note is free, and that makes windows, stacks and in-place filters fast. You only have to know when a second note for the same place is still in use.

| Move | Extra memory | Typical question |
|---|---|---|
| sort first | none | "closest", "overlapping", "smallest k", "all pairs" |
| read and write index | none | "in place", "remove", "return the new length" |
| two pointers from both ends | none | "pair in a sorted array", "palindrome", "container" |
| sliding window | O(1), or a small map | "longest / shortest part with …" |

## 1. Shared memory in DSA code

LeetCode hands you a slice, and you may change it. In your own programs and tests, a function that sorts its input surprises the caller:

```go
func median(nums []int) int {
	slices.Sort(nums) // sorts the caller's slice too
	return nums[len(nums)/2]
}
```

```go
nums := []int{9, 1, 8, 2, 7}
fmt.Println(median(slices.Clone(nums)), nums)
fmt.Println(median(nums), nums)
// ...
row := make([]int, 3)
bad := [][]int{row, row} // the same row twice
bad[0][0] = 5
good := make([][]int, 2)
for r := range good {
	good[r] = make([]int, 3) // a new row each time
}
good[0][0] = 5
fmt.Println(bad, good)
```

```text
7 [9 1 8 2 7]
7 [1 2 7 8 9]
[[5 0 0] [5 0 0]] [[5 0 0] [0 0 0]]
```

**What just happened:** with a clone, the original order survived. Without it, `median` sorted the caller's data, and every index that you had stored before would now point to another value. The grid `bad` contains the same row twice, so one write shows up in two rows. That's Python's `[[0] * 3] * 2` in Go clothes.

These are the three places to check when a result looks strange:

1. **A function sorted or overwrote its input.** Clone first if the old order still matters.
2. **Two rows are the same slice.** Create each row in the loop.
3. **You stored a slice that you keep changing,** such as `path` in backtracking. Store `slices.Clone(path)`. Exercise 6 of [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md#exercise-6--repair-the-subsets-hard) is about this bug.

## 2. Removing values

```go
s := []int{10, 20, 30, 40, 50}
s = s[:len(s)-1] // the last value: O(1)
fmt.Println(s)
s = slices.Delete(s, 1, 2) // s[1], keeps the order: O(n)
fmt.Println(s)
s = []int{10, 20, 30, 40, 50}
s[1] = s[len(s)-1] // s[1], the last value fills the gap: O(1)
s = s[:len(s)-1]
fmt.Println(s)
```

```text
[10 20 30 40]
[10 30 40]
[10 50 30 40]
```

**What just happened:** cutting off the last value only changes the length. `slices.Delete` moves all later values one place to the left. The third way puts the last value into the gap. It's Rust's `swap_remove`, and it's O(1), but the order is gone.

| You want to remove | Use | Cost |
|---|---|---|
| the last value | `s = s[:len(s)-1]` | O(1) |
| one value, order doesn't matter | overwrite it with the last one, then cut | O(1) |
| one value, order matters | `slices.Delete(s, i, i+1)` | O(n) |
| many values | `slices.DeleteFunc(s, func(v int) bool { … })` | O(n) for all together |

The last row matters. I removed all even numbers from 100,000 values (30 December 2026, author's machine, `-bench Delete`): `slices.Delete` in a loop took 294 ms, one `DeleteFunc` took 0.4 ms.

## 3. One index reads, one index writes

Many Easy problems say "change the array in place and return the new length". The pattern: `v` is what you read, and `write` is the next free place in the result.

```go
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
```

```text
4 [1 2 5 7] [1 2 5 7 2 5 7 7]
```

**What just happened:** this is [Remove Duplicates from Sorted Array](https://leetcode.com/problems/remove-duplicates-from-sorted-array/) (Easy). Everything in front of `write` is the finished result. A value is kept if it differs from the last one that was kept. `write` never overtakes the reading index, so nothing is overwritten before it was read. Behind the first `k` values, old data remains, and the judge ignores it.

The form `kept := nums[:0]` with `append` does the same thing. It's nice if you return the slice. If you return a length, a plain index is clearer.

## 4. Sorting

`slices.Sort` handles numbers and strings. For everything else, `slices.SortFunc` takes a function that compares two elements. It returns a negative number if `a` comes first, a positive one if `b` comes first, and 0 if they're equal.

```go
slices.SortFunc(nums, func(a, b int) int { return cmp.Compare(b, a) }) // descending
// ...
players := []player{{"Mia", 7}, {"Ben", 9}, {"Ada", 7}, {"Tom", 3}}
byPoints := slices.Clone(players)
slices.SortStableFunc(byPoints, func(a, b player) int { return cmp.Compare(b.points, a.points) })
fmt.Println(byPoints)
slices.SortFunc(players, func(a, b player) int {
	return cmp.Or(cmp.Compare(b.points, a.points), cmp.Compare(a.name, b.name))
})
fmt.Println(players)
```

```text
[8 5 2 1]
[{Ben 9} {Mia 7} {Ada 7} {Tom 3}]
[{Ben 9} {Ada 7} {Mia 7} {Tom 3}]
```

**What just happened:**

- **Descending:** swap `a` and `b` in the comparison.
- **Stable:** `SortStableFunc` leaves equal elements in their old order, so Mia stays in front of Ada. Python's `sort` and Rust's `sort` are always stable. In Go, **`Sort` and `SortFunc` aren't**.
- **Several keys:** `cmp.Or` (since Go 1.22) returns its first argument that isn't 0. Here: more points first, then names in alphabetical order. That's Python's `key=lambda p: (-p.points, p.name)`.

Sometimes you need the sorted order, but the values must stay where they are. Then sort the indexes:

```go
heights := []int{180, 165, 172}
order := []int{0, 1, 2} // sort the indexes, leave the data alone
slices.SortFunc(order, func(i, j int) int { return cmp.Compare(heights[i], heights[j]) })
fmt.Println(order, heights)
```

```text
[1 2 0] [180 165 172]
```

**What just happened:** the elements of `order` are indexes, and the comparison looks up the heights. The smallest height is at index 1.

One million random numbers, 30 December 2026, author's machine (`-bench Sort`):

| Function | Time | Use it for |
|---|---|---|
| `slices.Sort` | 68 ms | numbers and strings, ascending |
| `slices.SortFunc` | 105 ms | everything with a rule |
| `sort.Slice` | 139 ms | nothing new; you'll see it in older solutions |
| `slices.SortStableFunc` | 274 ms | when equal elements must keep their order |

All of them are O(n log n) comparisons and sort in place. `slices.Sort` uses [pattern-defeating quicksort](https://go.dev/doc/go1.19), which can't be driven into O(n²). `sort.Slice` takes a function that says "is `s[i]` smaller than `s[j]`?" and gets **indexes**, not values.

## 5. `a - b` isn't a comparison

Many solutions on the web compare with `return a - b`. It's short, and it breaks:

```go
nums := []int{1, math.MinInt, 5}
slices.SortFunc(nums, func(a, b int) int { return a - b }) // overflows
fmt.Println(slices.IsSorted(nums))
```

```text
false
```

**What just happened:** `1 - math.MinInt` is too large for an `int`. It wraps around and becomes negative, so 1 seems to be the smaller one. For values up to 10⁹, `a - b` is fine, and you may use it on LeetCode when the limits allow it. `cmp.Compare` is always right, and it works for strings and floats too.

## 6. Grids

A grid is a slice of rows. `len(grid)` is the number of rows, `len(grid[0])` the number of columns. The four neighbours come from a small table of directions:

```go
dirs := [4][2]int{{-1, 0}, {0, 1}, {1, 0}, {0, -1}} // up, right, down, left
for _, d := range dirs {
	r, c := 0+d[0], 2+d[1] // the neighbours of row 0, column 2
	if r >= 0 && r < rows && c >= 0 && c < cols {
		fmt.Print(grid[r][c], " ")
	}
}
```

```text
6 2 
```

**What just happened:** the cell at row 0, column 2 of `{1 2 3}, {4 5 6}` is a corner. Up and right are outside, below is the 6, on the left the 2. Because `int` can be negative, the check `r >= 0` simply works. In Rust, the same code needs casts between `i32` and `usize`.

You can also store a grid as one flat slice. Row `r`, column `c` is then at `r*cols + c`:

```go
flat := make([]int, 0, rows*cols)
for _, row := range grid {
	flat = append(flat, row...)
}
fmt.Println(flat, flat[1*cols+2]) // row 1, column 2

shallow := slices.Clone(grid) // copies the headers of the rows only
shallow[0][0] = 99
fmt.Println(grid[0][0])
```

```text
[1 2 3 4 5 6] 6
99
```

**What just happened:** `flat[1*3+2]` is the 6. The last lines show a trap: `slices.Clone(grid)` copied only the outer slice. The rows are still shared, and the 99 landed in the original. To copy a grid, clone each row in a loop.

The sum of 3,000 × 3,000 cells (`-bench Grid`, same day and machine): row by row 7.6 ms, column by column 54 ms, flat slice 2.9 ms. Going down a column jumps to a different row in memory at each step, and the CPU cache is of little help. Keep the column in the inner loop. A flat slice is worth it for large grids and for visited marks. For ordinary problems, take the `[][]int` that you're given.

## 7. Two pointers

In a sorted slice you find a pair with a given sum in one pass, with one index at each end:

```go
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
```

```text
[3 4]
[]
```

**What just happened:** this is [Two Sum II](https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/) (Medium) with `[1 3 4 6 8 11]` and the targets 10 and 100. If the sum is too small, the left value can't be part of any solution: it was already paired with the largest value left. So `left++` loses nothing. The same argument holds for `right--`. Each step rules out one value, hence O(n).

For an empty slice, `right` starts at -1, and the loop doesn't run. No special case is needed. With `usize` in Rust, `len() - 1` would panic here.

## 8. Sliding windows

A window is a part `nums[left..right]` that moves from left to right. There are two kinds. A **fixed** window has `k` values:

```go
for i := k; i < len(nums); i++ {
	sum += nums[i] - nums[i-k] // one value comes in, one goes out
	best = max(best, sum)
}
```

A **variable** window grows with every step and shrinks while it breaks the rule:

```go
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
```

```text
12.75
6
```

**What just happened:** the first number is the best average of four neighbours in `[1 12 -5 -6 50 3]` ([LeetCode 643](https://leetcode.com/problems/maximum-average-subarray-i/), Easy). Each step added one value and subtracted one, whatever the size of `k`.

The second is the longest run of ones if you may turn two zeros into ones ([LeetCode 1004](https://leetcode.com/problems/max-consecutive-ones-iii/), Medium). The inner `for` looks like O(n²), but `left` only moves forward, at most `n` times in total. So the entire loop is O(n).

For the **longest** window, note the length after shrinking, when the window is valid again. For the **shortest** one, note it inside the inner loop, while the window is still valid. Exercise 4 needs the second form. In both cases, the length is `right - left + 1`.

You don't need `nums[left:right+1]` for this. If you want the window itself at the end, store `left` and the length, and slice once.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| sort ascending | `a.sort()` | `a.sort()` | `slices.Sort(a)` |
| sort descending | `a.sort(reverse=True)` | `a.sort_by(\|x, y\| y.cmp(x))` | `slices.SortFunc(a, …)` with `cmp.Compare(b, a)` |
| two keys | `key=lambda p: (-p.n, p.name)` | `.cmp(…).then(…)` | `cmp.Or(cmp.Compare(…), cmp.Compare(…))` |
| stable? | always | `sort` yes, `sort_unstable` no | only `SortStableFunc` |
| sorted copy | `sorted(a)` | clone, then sort | `slices.Clone`, then sort; or `slices.Sorted` for iterators |
| remove, any order | swap with the last, `pop` | `a.swap_remove(i)` | swap with the last, cut |
| filter in place | `a[:] = [x for x in a if ok(x)]` | `a.retain(ok)` | `a = slices.DeleteFunc(a, bad)` |
| reverse | `a.reverse()` | `a.reverse()` | `slices.Reverse(a)` |
| empty grid | `[[0] * c for _ in range(r)]` | `vec![vec![0; c]; r]` | a loop with `make` |
| part of a slice | `a[i:j]`, a copy | `&a[i..j]`, a view | `a[i:j]`, a view |

**The shift from Python.** You sort with a comparison of two values instead of a key for one. Every `key=` becomes a `cmp.Compare` of the two keys, and a minus sign becomes a swap of `a` and `b`. The functions change the slice and return nothing, like `a.sort()`. And a slice expression inside a loop costs nothing, so `a[i:]` isn't a hidden O(n) any more.

**The shift from Rust.** `slices.SortFunc` is `sort_unstable_by`, and `cmp.Or` replaces `.then(…)`. Floats can be sorted with a plain `slices.Sort`, NaN comes first. The mistakes that the borrow checker found for you, such as keeping a part of a slice while you sort the whole, now go through without a word.

## Visualize it

One pass of a variable window: the longest run of ones with at most one zero, in `1 0 1 1 0 1`.

```mermaid
flowchart LR
    A["right = 1<br/>[1 0]<br/>zeros 1"] --> B["right = 3<br/>[1 0 1 1]<br/>zeros 1, best 4"]
    B --> C["right = 4<br/>[1 0 1 1 0]<br/>zeros 2: too many"]
    C --> D["left moves to 2<br/>[1 1 0]<br/>zeros 1"]
    D --> E["right = 5<br/>[1 1 0 1]<br/>zeros 1, best 4"]
```

**Reading the diagram:** `right` visits every place once. `left` moves only in the fourth box, and it passes the first zero before it stops. A value that has left the window never comes back. Both ends together make at most 2n moves.

Which tool fits your problem?

```mermaid
flowchart TD
    A{"What is asked?"} -- "a part of neighbours:<br/>longest, shortest, best sum" --> B{"Does a larger window<br/>only get worse or only better?"}
    B -- "yes" --> C["sliding window, O(n)"]
    B -- "no, e.g. negative numbers" --> D["prefix sums with a map<br/>(lesson 05)"]
    A -- "a pair or triple" --> E["sort, then two pointers"]
    A -- "change in place" --> F["read and write index"]
    A -- "overlaps, order" --> G["sort with SortFunc"]
```

## Common mistakes

- **Sorting when the original indexes are asked.** After `slices.Sort`, the positions are gone. → Sort a slice of indexes, or use a map as in Two Sum.
- **Expecting `SortFunc` to be stable.** Small tests often look right by chance. → `SortStableFunc`, or add a second key.
- **Returning a `bool` from the comparison.** That's the old `sort.Slice` style, and it doesn't compile with `SortFunc`. → `cmp.Compare(a, b)`.
- **Calling `slices.Delete` inside a loop over the same slice.** It's O(n²), and the loop skips values. → `DeleteFunc`, or the write index.
- **Building a grid from one row,** `grid[r] = row`. All rows are the same. → `make` in the loop.
- **Copying a grid with `slices.Clone(grid)`.** The rows stay shared. → Clone each row.
- **Using `grid[0]` of an empty grid.** It panics. → Check `len(grid) == 0` first.
- **Using a sliding window with negative numbers in a sum.** Then a longer window may have a smaller sum, and shrinking is wrong. → Prefix sums with a map ([lesson 05](05_maps_and_sets.md)).
- **Forgetting to skip equal values in 3Sum.** You get the same triple twice. → Compare with the value before, not with the one after.

## Interview corner

**Q1. How do you remove an element from a slice, and what does it cost?**

<details><summary>Answer</summary>

If the order matters: `s = slices.Delete(s, i, i+1)`, which moves the rest and costs O(n). If it doesn't: `s[i] = s[len(s)-1]; s = s[:len(s)-1]`, which is O(1). For many elements use `slices.DeleteFunc`, one pass for all. Since Go 1.22, `Delete` and `DeleteFunc` also set the freed places at the end to zero, so that no old pointers stay alive there.
</details>

**Q2. Which sorting algorithm does Go use? Is it stable?**

<details><summary>Answer</summary>

`slices.Sort` and `slices.SortFunc` use pattern-defeating quicksort: quicksort with insertion sort for small parts and heapsort as a fallback, so the worst case stays O(n log n). It isn't stable. `slices.SortStableFunc` is stable, and slower. It works in place, too.
</details>

**Q3. Why shouldn't a comparison function return `a - b`?**

<details><summary>Answer</summary>

The subtraction can overflow. If `a` is large and `b` is very negative, the result wraps around and has the wrong sign, and the order becomes wrong without an error. `cmp.Compare` has no such problem and works for strings and floats as well.
</details>

**Q4. Why is a sliding window O(n) although it contains two nested loops?**

<details><summary>Answer</summary>

Count the moves, not the loops. The right end moves n times. The left end only moves forward, so all runs of the inner loop together make at most n steps. That's at most 2n steps in total. This is an amortized argument, like the one for `append`.
</details>

**Q5. How would you represent a grid if speed matters?**

<details><summary>Answer</summary>

As one flat slice with the index `r*cols + c`. It needs one allocation instead of one per row, all cells lie next to each other, and a cell can be named by a single `int`, which is handy for visited marks and queues. In both forms, the inner loop should run along the row.
</details>

**Q6. You need the three largest of a million numbers. Do you sort?**

<details><summary>Answer</summary>

Sorting works and costs O(n log n). One pass with three variables is O(n). For any k, a heap of size k needs O(n log k). Neither changes the input. In an interview, mention sorting as the simple answer first and then improve it.
</details>

## Exercises

Open `code/exercises/d02_slices_and_sorting_for_dsa/exercises.go`. The functions have LeetCode's names and types. All tests fail at the start.

### Exercise 1 — zeros to the end (easy)

`moveZeroes(nums)` moves all zeros to the end, in place. The other numbers keep their order ([LeetCode 283](https://leetcode.com/problems/move-zeroes/), Easy).

<details><summary>Solution</summary>

```go
func moveZeroes(nums []int) {
	write := 0
	for read, v := range nums {
		if v != 0 {
			nums[write], nums[read] = nums[read], nums[write]
			write++
		}
	}
}
```
Everything in front of `write` is finished, and between `write` and `read` there are only zeros. The swap brings the next number forward and sends a zero back. `slices.DeleteFunc` works as well, because since Go 1.22 it sets the freed places at the end to zero.
</details>

### Exercise 2 — sorted squares (easy)

`nums` is sorted and may contain negative numbers. `sortedSquares(nums)` returns the squares in ascending order, in O(n) and without sorting ([LeetCode 977](https://leetcode.com/problems/squares-of-a-sorted-array/), Easy). Where can the largest square be?

<details><summary>Solution</summary>

```go
func sortedSquares(nums []int) []int {
	out := make([]int, len(nums))
	left, right := 0, len(nums)-1
	for i := len(out) - 1; i >= 0; i-- { // the largest square comes first, at the end
		l, r := nums[left]*nums[left], nums[right]*nums[right]
		if l > r {
			out[i] = l
			left++
		} else {
			out[i] = r
			right--
		}
	}
	return out
}
```
The largest square is always at one of the two ends. So fill the result from the back. The size is known, hence `make([]int, len(nums))` with an index and no `append`.
</details>

### Exercise 3 — merge intervals (medium)

`merge(intervals)` joins all intervals that overlap or touch ([LeetCode 56](https://leetcode.com/problems/merge-intervals/), Medium). The input isn't sorted.

<details><summary>Solution</summary>

```go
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
```
After sorting by the start, an interval can only overlap the last one in the result. `last` is a slice, so writing to `last[1]` changes the result: here the sharing is useful. Without `max`, `[1 10]` followed by `[2 3]` would shrink to `[1 3]`. The clone keeps the input's rows unchanged.
</details>

### Exercise 4 — the shortest window (medium)

All numbers are positive. `minSubArrayLen(target, nums)` returns the length of the shortest window whose sum is at least `target`, or 0 ([LeetCode 209](https://leetcode.com/problems/minimum-size-subarray-sum/), Medium).

<details><summary>Solution</summary>

```go
func minSubArrayLen(target int, nums []int) int {
	best := len(nums) + 1 // longer than any window
	sum, left := 0, 0
	for right, v := range nums {
		sum += v
		for sum >= target { // valid: note the length, then shrink
			best = min(best, right-left+1)
			sum -= nums[left]
			left++
		}
	}
	if best > len(nums) {
		return 0
	}
	return best
}
```
"Shortest" means: shrink while the window is still valid, and note the length each time. `len(nums) + 1` serves as infinity and can't overflow.
</details>

### Exercise 5 — turn the picture (medium)

`rotate(matrix)` turns a square grid by 90 degrees clockwise, without a second grid ([LeetCode 48](https://leetcode.com/problems/rotate-image/), Medium). Hint: what happens if you mirror it at the diagonal and then reverse each row?

<details><summary>Solution</summary>

```go
func rotate(matrix [][]int) {
	for r := range matrix {
		for c := r + 1; c < len(matrix); c++ {
			matrix[r][c], matrix[c][r] = matrix[c][r], matrix[r][c]
		}
	}
	for _, row := range matrix {
		slices.Reverse(row)
	}
}
```
The inner loop starts at `r + 1`. If it started at 0, every pair would be swapped twice, and nothing would change. `row` in the second loop is a copy of the header, but it points to the real row, so `slices.Reverse` works on the grid.
</details>

### Exercise 6 — three numbers with sum zero (hard)

`threeSum(nums)` returns all different triples of numbers with the sum 0 ([LeetCode 15](https://leetcode.com/problems/3sum/), Medium). The same triple may not appear twice. Aim for O(n²).

<details><summary>Solution</summary>

```go
func threeSum(nums []int) [][]int {
	slices.Sort(nums)
	var out [][]int
	for i := 0; i < len(nums)-2; i++ {
		if i > 0 && nums[i] == nums[i-1] {
			continue // this first number was done already
		}
		left, right := i+1, len(nums)-1
		for left < right {
			sum := nums[i] + nums[left] + nums[right]
			switch {
			case sum < 0:
				left++
			case sum > 0:
				right--
			default:
				out = append(out, []int{nums[i], nums[left], nums[right]})
				left++
				for left < right && nums[left] == nums[left-1] {
					left++ // skip equal second numbers
				}
			}
		}
	}
	return out
}
```
Sorting makes equal numbers neighbours, so that you can skip them, and it allows two pointers for the second and third number. The condition `len(nums)-2` is negative for short inputs, and the loop doesn't start. `[]int{…}` creates a new slice for each triple, so nothing is shared.
</details>

## Recap

- Slicing shares memory. Clone before you sort if the caller still needs the order, and give each grid row its own `make`.
- Remove the last value or swap with the last: O(1). `slices.Delete`: O(n). For many values: one `DeleteFunc`.
- A read index and a write index rewrite a slice in place.
- `slices.Sort` for simple values, `SortFunc` with `cmp.Compare` for rules, `cmp.Or` for several keys, `SortStableFunc` if equal elements must keep their order.
- `a - b` can overflow. `cmp.Compare` can't.
- Walk grids row by row, and check borders with `r >= 0 && r < rows`.
- Two pointers need sorted data. A window needs a rule that only gets worse as the window grows.
- Longest window: note the length after shrinking. Shortest: while shrinking.

## Go deeper

- [08-dsa, lesson 04 — Two pointers](../../08-dsa/04_two_pointers.ipynb), [lesson 05 — Sliding window](../../08-dsa/05_sliding_window.ipynb) and [lesson 07 — Sorting algorithms](../../08-dsa/07_sorting_algorithms.ipynb) — the patterns in depth, with pictures.
- [Vec and slices in Rust](../../09-rust/05-data-structures/02_vec_and_slices_internals.md) — the same lesson with a borrow checker.
- [Package slices](https://pkg.go.dev/slices) — read the examples of `SortFunc`, `DeleteFunc` and `Compact`.
- [Package cmp](https://pkg.go.dev/cmp) — two functions that you'll need all the time.
- [Pattern-defeating Quicksort](https://arxiv.org/abs/2106.05123) — the paper behind `slices.Sort`.
- [SliceTricks](https://go.dev/wiki/SliceTricks) — a long list of slice idioms; most of them are functions in `slices` today.
- LeetCode, in this order: [Remove Element](https://leetcode.com/problems/remove-element/) (Easy) · [Merge Sorted Array](https://leetcode.com/problems/merge-sorted-array/) (Easy) · [Sort Colors](https://leetcode.com/problems/sort-colors/) (Medium) · [Rotate Array](https://leetcode.com/problems/rotate-array/) (Medium) · [Container With Most Water](https://leetcode.com/problems/container-with-most-water/) (Medium) · [Spiral Matrix](https://leetcode.com/problems/spiral-matrix/) (Medium) · [Largest Number](https://leetcode.com/problems/largest-number/) (Medium) · [Trapping Rain Water](https://leetcode.com/problems/trapping-rain-water/) (Hard).

**Next:** [lesson 03 — Binary search and sorted data](03_binary_search_and_sorted_data.md).
