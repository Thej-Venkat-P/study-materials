# Advanced structures — bits, range sums, and tables for dynamic programming

**13 · Go › Data structures · Lesson 11** · ~50 min · Level: Stretch · Prerequisites: [Graphs and union-find](10_graphs_and_union_find.md), [Maps and sets](05_maps_and_sets.md), [Rust: advanced structures](../../09-rust/05-data-structures/12_advanced_structures_for_dsa.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d11...` · benchmark: `go test -bench . -benchmem ./examples/d11...`
> **Check your exercises:** `go test ./exercises/d11...`, one exercise only: `go test ./exercises/d11... -run TestMinDistance` · solutions in `code/solutions/d11_advanced_structures/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

This is a **Stretch** lesson: a toolbox for harder problems. The ideas are the same in every language, and the DSA track explains them at length. Here you get the Go version of each tool, ready to copy, and the traps that are special to Go.

## What you'll learn

- Use Go's bit operators, including `&^`, and the package `math/bits`.
- Answer range-sum questions in O(1) with prefix sums, in one and two dimensions.
- Keep sums up to date with a Fenwick tree, and any other combination with a segment tree.
- Write dynamic programming with a memo, a table and two rolling rows, and know what each costs.

## Big picture

"What is the sum from March to June?" You can add four numbers every time. Or you keep a running total for every month and subtract two of them. All structures in this lesson work like this: **prepare something once, so that each question becomes cheap.** They differ in how much they cost to update.

| Values change? | Question | Structure | One question | One update |
|---|---|---|---|---|
| no | sum of a range | prefix sums | O(1) | O(n), build again |
| yes | sum of a range | Fenwick tree | O(log n) | O(log n) |
| yes | min, max or any combination | segment tree | O(log n) | O(log n) |
| – | "best result for the rest" | memo or DP table | O(1) after it's filled | – |

## 1. Bits

```go
x := 0b101100 // 44
fmt.Println("bit 2 set:", x>>2&1 == 1, "bit 0 set:", x&1 == 1)
fmt.Printf("set bit 0:      %06b\n", x|1<<0)
fmt.Printf("clear bit 2:    %06b\n", x&^(1<<2)) // "and not"
fmt.Printf("turn bit 1:     %06b\n", x^1<<1)
fmt.Printf("lowest bit:     %06b\n", x&-x)
fmt.Printf("without it:     %06b\n", x&(x-1))
fmt.Println("ones:", bits.OnesCount(uint(x)), "zeros at the end:", bits.TrailingZeros(uint(x)), "length:", bits.Len(uint(x)))
```

```text
bit 2 set: true bit 0 set: false
set bit 0:      101101
clear bit 2:    101000
turn bit 1:     101110
lowest bit:     000100
without it:     101000
ones: 3 zeros at the end: 2 length: 6
1<<3 - 1 = 7
```

**What just happened:** three things differ from Python and Rust.

- `&^` means "and not". It clears the bits that are set on the right side. The other languages write `x & ~mask` or `x & !mask`.
- "Not" is `^x`, with one operand. The `~` is reserved for constraints of generics: `cannot use ~ outside of interface or type constraint (use ^ for bitwise complement)`.
- **`<<` binds as tightly as `*`.** So `1<<3 - 1` is 7 in Go. In Python and Rust the same characters give 4, because minus comes first there. `gofmt` shows you the order with its spaces.

The functions of [`math/bits`](https://pkg.go.dev/math/bits) want a `uint`, so convert first. A number can also stand for a **set**: bit `i` says whether item `i` is in it. Counting from 0 to 2ⁿ - 1 then lists all subsets:

```go
for mask := range 1 << len(letters) {
	subset := []byte{}
	for i := range len(letters) {
		if mask>>i&1 == 1 {
			subset = append(subset, letters[i])
		}
	}
	fmt.Printf("%q ", subset)
}
```

```text
"" "a" "b" "ab" "c" "ac" "bc" "abc" 
```

## 2. Prefix sums in one and two dimensions

`sums[i]` is the sum of the **first `i`** numbers. So the slice has one place more than the input, and `sums[0]` is 0. The sum of `nums[low:high]` is `sums[high] - sums[low]`, with the same half-open range as in a slice expression. (With a map, prefix sums also count subarrays with a given sum: [lesson 05](05_maps_and_sets.md).)

The same works for rectangles:

```go
// NewSums needs O(rows x columns) once.
func NewSums(m [][]int) Sums {
	s := make(Sums, len(m)+1) // one more row and column, full of zeros
	s[0] = make([]int, len(m[0])+1)
	for r, line := range m {
		s[r+1] = make([]int, len(line)+1)
		for c, v := range line {
			s[r+1][c+1] = v + s[r][c+1] + s[r+1][c] - s[r][c]
		}
	}
	return s
}

// Rect adds up the rows r1 to r2-1 and the columns c1 to c2-1.
func (s Sums) Rect(r1, c1, r2, c2 int) int {
	return s[r2][c2] - s[r1][c2] - s[r2][c1] + s[r1][c1]
}
```

```text
[0 3 4 8 9 14] nums[1:4] adds up to 6
lower right 2x2: 28
```

**What just happened:** `Rect` takes the large rectangle from the corner, subtracts the part above and the part on the left, and adds back the piece that was subtracted twice. The additional row and column of zeros spare you every `if r > 0`.

## 3. Fenwick tree: sums that change

If one number changes, all later prefix sums are wrong. A **Fenwick tree** keeps partial sums of cleverly chosen lengths. Place `i` holds the sum of the last `i & -i` numbers up to `i`. To ask or to update, you jump by the lowest bit:

```go
// Fenwick keeps sums of numbers that change. Place 0 isn't used.
type Fenwick []int

// NewFenwick starts with n zeros.
func NewFenwick(n int) Fenwick { return make(Fenwick, n+1) }

// Add adds delta to number i: O(log n).
func (f Fenwick) Add(i, delta int) {
	for i++; i < len(f); i += i & -i {
		f[i] += delta
	}
}

// Sum adds up the first n numbers: O(log n).
func (f Fenwick) Sum(n int) int {
	sum := 0
	for ; n > 0; n -= n & -n {
		sum += f[n]
	}
	return sum
}
```

```text
numbers 2 to 5: 19
after +10:      29
```

**What just happened:** `Sum(6)` read only two places: 6 (the numbers 4 and 5) and 4 (the numbers 0 to 3). The value receivers are fine, because the methods change the shared array and never the length. To **set** a number, add the difference between new and old.

## 4. Segment tree: any combination

A Fenwick tree needs subtraction, and you can't "subtract" a minimum. A **segment tree** stores the combined value of every half, quarter and so on:

```mermaid
flowchart TD
    A["1: min = 1"] --> B["2: min = 2"]
    A --> C["3: min = 1"]
    B --> D["4: 5"]
    B --> E["5: 2"]
    C --> F["6: 8"]
    C --> G["7: 1"]
```

The picture shows the values 5, 2, 8, 1. The number before each colon is the place in the slice.

With generics, one type serves all combinations. The values are in the second half of a slice, and node `i` covers the nodes `2i` and `2i+1`, similar to a heap:

```go
// Set changes value i: O(log n).
func (t *SegTree[T]) Set(i int, v T) {
	i += t.n
	t.tree[i] = v
	for i /= 2; i > 0; i /= 2 {
		t.tree[i] = t.combine(t.tree[2*i], t.tree[2*i+1])
	}
}

// Query combines the values low to high-1: O(log n).
func (t *SegTree[T]) Query(low, high int) T {
	left, right := t.neutral, t.neutral
	for low, high = low+t.n, high+t.n; low < high; low, high = low/2, high/2 {
		if low%2 == 1 {
			left = t.combine(left, t.tree[low])
			low++
		}
		if high%2 == 1 {
			high--
			right = t.combine(t.tree[high], right)
		}
	}
	return t.combine(left, right)
}
```

```go
t := NewSegTree([]int{5, 2, 8, 1, 9, 3}, math.MaxInt, func(a, b int) int { return min(a, b) })
fmt.Println(t.Query(0, 3), t.Query(2, 6))
t.Set(3, 7)
fmt.Println(t.Query(2, 6))
```

```text
2 1
3
```

**What just happened:** a query climbs up from both ends of the range and takes only the nodes that lie completely inside. `neutral` is the value that changes nothing: `math.MaxInt` for min, `math.MinInt` for max, 0 for a sum. You can't pass the built-in `min` as a value (`min (built-in) must be called`), so wrap it in a function.

## 5. Dynamic programming: memo, table, rolling rows

The example computes the length of the longest common subsequence of two words, for "stone" and "longest" it's 3 ("one"). Top down, with a memo:

```go
type state struct{ i, j int }
memo := map[state]int{}
var solve func(i, j int) int
solve = func(i, j int) int {
	if i == len(a) || j == len(b) {
		return 0
	}
	if v, ok := memo[state{i, j}]; ok {
		return v
	}
	best := 0
	if a[i] == b[j] {
		best = 1 + solve(i+1, j+1)
	} else {
		best = max(solve(i+1, j), solve(i, j+1))
	}
	memo[state{i, j}] = best
	return best
}
```

A struct as the key plays the role of Python's tuple in `@cache`. Bottom up, each row needs only the one before it, so two rows are enough:

```go
prev, cur := make([]int, len(b)+1), make([]int, len(b)+1)
for i := range len(a) {
	for j := range len(b) {
		if a[i] == b[j] {
			cur[j+1] = prev[j] + 1
		} else {
			cur[j+1] = max(prev[j+1], cur[j])
		}
	}
	prev, cur = cur, prev // the old row will be overwritten
}
return prev[len(b)]
```

Two texts with 1,000 letters each (best of five runs with `-cpu 1`, 31 December 2026, on the author's machine):

```text sample
BenchmarkLCSMemo   105797171 ns/op   55920312 B/op   4117 allocs/op
BenchmarkLCSTable    2204277 ns/op    8224768 B/op   1002 allocs/op
BenchmarkLCSRows      876202 ns/op      16384 B/op      2 allocs/op
```

**What the numbers show:** all three do the same calculation. The map made it about 50 times slower than the full table, and more than 100 times slower than two rows. So write the memo version first, because it follows directly from the idea. If it's too slow, replace the map with a `[][]int` filled with -1, or turn it into a table.

**The trap:** `prev = cur` copies the slice header, not the row. Both names then mean the same row, and the next round overwrites what it still wants to read. Swap the two, as above, or use `copy(prev, cur)`.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| clear bits | `x & ~m` | `x & !m` | `x &^ m` |
| count ones | `x.bit_count()` | `x.count_ones()` | `bits.OnesCount(uint(x))` |
| `1 << n - 1` | 2ⁿ⁻¹ | 2ⁿ⁻¹ | 2ⁿ - 1 |
| prefix sums | `accumulate(a, initial=0)` | `scan`, or a loop | a loop |
| memo | `@cache` | `HashMap<(usize, usize), i64>` | `map[state]int` or `[][]int` |
| table | `[[0] * m for _ in range(n)]` | `vec![vec![0; m]; n]` | a loop with `make` per row |
| rolling rows | `prev = cur`, with a new `cur` | `mem::swap(&mut prev, &mut cur)` | `prev, cur = cur, prev` |

**The shift from Python.** There's no `@cache`, so the memo is your job. Integers have 64 bits and wrap around, so a problem that says "modulo 10⁹ + 7" really needs the `%` in every step. In return, a million table cells take milliseconds.

**The shift from Rust.** The types get simpler, since everything is `int`, and `i & -i` needs no `wrapping_neg`. But `prev = cur`, which Rust would treat as a move and check, compiles here and gives wrong numbers.

## Visualize it

```mermaid
flowchart TD
    A["Many questions about ranges"] --> B{"do the values change<br/>between questions?"}
    B -- "no" --> C{"sum or min/max?"}
    C -- "sum" --> D["prefix sums"]
    C -- "min or max" --> E["segment tree,<br/>or a deque for a sliding window"]
    B -- "yes" --> F{"can you subtract?"}
    F -- "yes: sum, count" --> G["Fenwick tree"]
    F -- "no: min, max, gcd" --> E
```

**Reading the diagram:** answer the questions from top to bottom, and you end at the simplest tool that fits. A Fenwick tree is ten lines, a segment tree about thirty. In an interview the shorter one is also the one with fewer mistakes.

## Common mistakes

- **`prev = cur` with rolling rows.** One row with two names. → Swap them, or `copy`.
- **Building a table with one shared row.** `row := make([]int, m)`, and then the same `row` in every line. → Call `make` inside the loop.
- **Sums without the leading 0.** Then every range from the start needs a special case. → Length `n+1`.
- **Fenwick index 0.** `0 & -0` is 0, and `Add` would run forever. → Shift by one, as `Add` does.
- **Reading a missing memo entry as 0.** 0 may be a real result. → Use comma ok, or fill the table with -1.
- **A mask for 40 items.** 2⁴⁰ subsets never finish. → Masks work up to about 20 items.

## Interview corner

**Q1. Prefix sums, Fenwick tree or segment tree?**

<details><summary>Answer</summary>

Prefix sums if the values don't change: O(1) per question. A Fenwick tree if they change and the operation can be undone, like a sum: O(log n) for both, very little code. A segment tree for everything that can be combined, such as min, max or gcd, or if whole ranges are updated at once (with lazy propagation).
</details>

**Q2. How can you save memory in a two-dimensional DP, and what do you lose?**

<details><summary>Answer</summary>

If a cell depends only on the current and the previous row, two rows are enough, O(columns) instead of O(rows × columns). You lose the way back: you know the length of the best solution, but to reconstruct the solution itself you need the full table, or a cleverer algorithm.
</details>

**Q3. What does `x & (x-1)` do, and what is it good for?**

<details><summary>Answer</summary>

It removes the lowest one. If the result is 0, `x` had at most one bit, so a positive `x` is a power of two exactly if `x&(x-1) == 0`. Repeating it until 0 counts the ones, with as many rounds as there are ones. `math/bits` does that faster with `OnesCount`.
</details>

**Q4. Why is a memo with a map so much slower than a table?**

<details><summary>Answer</summary>

Both have the same number of states. But every map access hashes the key and searches a group of slots, and a growing map moves its entries. The table calculates an address and reads a neighbour of the last value, which is probably in the cache already. The map is better only if few of the possible states occur.
</details>

## Exercises

Open `code/exercises/d11_advanced_structures/exercises.go`.

### Exercise 1 — count the ones (easy)

`countBits(n)` returns how many ones each number from 0 to `n` has in binary ([LeetCode 338](https://leetcode.com/problems/counting-bits/), Easy). Don't use `math/bits`. How does a number differ from the same number without its lowest one?

<details><summary>Solution</summary>

```go
func countBits(n int) []int {
	ones := make([]int, n+1)
	for i := 1; i <= n; i++ {
		ones[i] = ones[i&(i-1)] + 1 // i without its lowest one is smaller, so it's done already
	}
	return ones
}
```
Dynamic programming in one line: the answer for `i` comes from a smaller number.
</details>

### Exercise 2 — sums of blocks (medium)

`matrixBlockSum(mat, k)` replaces each cell with the sum of all cells at most `k` rows and `k` columns away ([LeetCode 1314](https://leetcode.com/problems/matrix-block-sum/), Medium).

<details><summary>Solution</summary>

```go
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
```
`s` is the table of section 2. The built-in `max` and `min` cut the block at the edges, and with half-open ranges there's exactly one `+1`.
</details>

### Exercise 3 — repair the edit distance (medium)

`minDistance(word1, word2)` counts the steps that turn one word into the other: insert, delete or replace a letter ([LeetCode 72](https://leetcode.com/problems/edit-distance/), Medium). The formula in the code is correct, the results aren't.

<details><summary>Solution</summary>

```go
prev, cur = cur, prev // two rows, and they change roles
```
The code said `prev = cur`. After the first round both names meant the same row, and `prev[j]` had already been overwritten when it was read. Each round sets `cur[0]` again, so the old values in the recycled row do no harm.
</details>

### Exercise 4 — smaller numbers to the right (hard)

`countSmaller(nums)` returns for each number how many smaller ones stand to the right of it ([LeetCode 315](https://leetcode.com/problems/count-of-smaller-numbers-after-self/), Hard). All numbers are between -10,000 and 10,000. Walk from right to left and count what you've seen in a Fenwick tree.

<details><summary>Solution</summary>

```go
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
```
The tree is indexed by **value**, not by position. The question "how many smaller numbers have I seen?" is then a prefix sum. If the values could be large, you'd first sort them and use their rank.
</details>

## Recap

- Go has `&^` for "and not", `^x` for "not", and `<<` binds as tightly as `*`.
- Prefix sums have length `n+1` and answer with one subtraction, in two dimensions with three operations.
- A Fenwick tree handles changing sums in ten lines. A segment tree handles everything that can be combined.
- Start dynamic programming with a memo, move to a table when speed counts, and keep only two rows if that's enough.
- Swap rolling rows with `prev, cur = cur, prev`.

## Go deeper

- [Advanced data structures](../../08-dsa/23_advanced_data_structures.ipynb), [Bit manipulation](../../08-dsa/22_bit_manipulation_and_math.ipynb) and [Dynamic programming patterns](../../08-dsa/21_dynamic_programming_patterns.ipynb) in the DSA track — the ideas step by step, in Python.
- [Fenwick Tree](https://cp-algorithms.com/data_structures/fenwick.html) — with range updates and two dimensions.
- [Efficient and easy segment trees](https://codeforces.com/blog/entry/18051) — the source of the compact form in section 4, up to lazy propagation.
- [Go specification: operators](https://go.dev/ref/spec#Operators) — the table with the five levels of precedence.
- LeetCode, in this order: [Single Number](https://leetcode.com/problems/single-number/) (Easy) · [Range Sum Query 2D - Immutable](https://leetcode.com/problems/range-sum-query-2d-immutable/) (Medium) · [Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/) (Medium) · [Longest Common Subsequence](https://leetcode.com/problems/longest-common-subsequence/) (Medium) · [Coin Change](https://leetcode.com/problems/coin-change/) (Medium) · [Partition to K Equal Sum Subsets](https://leetcode.com/problems/partition-to-k-equal-sum-subsets/) (Medium).

**Next:** [lesson 12 — Choosing the right structure](12_choosing_the_right_structure.md).
