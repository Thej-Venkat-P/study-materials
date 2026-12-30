# Complexity and DSA in Go — what each operation costs, and how to solve LeetCode problems in Go

**13 · Go › Data structures · Lesson 01** · ~75 min · Level: Core · Prerequisites: [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md), [Structs, methods and pointers](../01-basics/06_structs_methods_and_pointers.md), [Complexity analysis](../../08-dsa/01_complexity_analysis.ipynb), [Complexity and DSA in Rust](../../09-rust/05-data-structures/01_complexity_and_dsa_in_rust.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d01...`
> **Check your exercises:** `go test ./exercises/d01...`, one exercise only: `go test ./exercises/d01... -run TestReverse` · solutions in `code/solutions/d01_complexity_and_dsa_in_go/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Name the cost of every built-in operation on slices, maps and strings, and of the packages `slices` and `container/...`.
- Measure two data structures against each other with a benchmark of ten lines.
- Write a solution in LeetCode's Go format, test it on your machine and paste it.
- Build linked lists and trees for local tests in one line.
- Use the 64-bit `int` safely: "infinity", overflow, modulo with negative numbers.
- Read the limits of a problem and tell which running time they allow.

## Big picture

This section is about solving algorithm problems in Go. [`08-dsa`](../../08-dsa/README.md) teaches the patterns. Here you learn how to write them in Go.

Go suits this well. A solution is a plain function, `int` is large enough for nearly everything, and pointers make lists and trees easy. The standard library is small, though. It's like a kitchen with one good knife, one pan and one pot: you cook nearly everything with a slice, a map and a struct. There's no sorted map, no set type and no ready-made priority queue. This section shows how to build those few missing tools quickly.

| You need | Python | Rust | Go |
|---|---|---|---|
| growable array, stack | `list` | `Vec` | slice |
| hash map | `dict` | `HashMap` | `map` |
| set | `set` | `HashSet` | `map[T]bool` or `map[T]struct{}` |
| queue, deque | `collections.deque` | `VecDeque` | slice, or a ring buffer that you write |
| priority queue | `heapq` | `BinaryHeap` | `container/heap` plus five small methods |
| sorted map | `sortedcontainers` (a package) | `BTreeMap` | nothing; sorted slice or a package |
| linked list | rarely needed | `LinkedList` | `container/list`, or your own nodes |

## 1. What each operation costs

`n` is the number of elements. "Amortized" means: a single call may be slow because memory has to move, but the average over many calls is constant.

| Operation | Cost | Remember |
|---|---|---|
| `s[i]`, `s[i] = x`, `len(s)`, `cap(s)` | O(1) | |
| `s[i:j]` for slices and strings | O(1) | copies nothing, shares memory |
| `append(s, x)` | O(1) amortized | O(n) when it has to move |
| `s = s[:len(s)-1]`, `s = s[1:]` | O(1) | pop at the end, pop at the front |
| `slices.Insert(s, i, x)`, `slices.Delete(s, i, j)` | O(n) | moves everything behind `i` |
| `slices.Clone(s)`, `copy`, `slices.Reverse` | O(n) | |
| `slices.Contains`, `slices.Index`, `slices.Max`, `slices.Equal` | O(n) | |
| `slices.Sort`, `SortFunc` | O(n log n) | |
| `slices.BinarySearch` | O(log n) | only on sorted data |
| `m[k]`, `m[k] = v`, `delete(m, k)` | O(1) on average | plus the time to hash the key: O(length) for strings |
| `for k, v := range m`, `clear(m)` | O(size of the table) | in random order |
| `heap.Push`, `heap.Pop`, `heap.Fix` | O(log n) | `heap.Init` is O(n) |
| `list.PushFront`, `list.Remove`, `list.MoveToFront` | O(1) | `container/list`; one allocation per element |
| `s1 == s2`, `s1 < s2` for strings | O(length) | |
| `s1 + s2`, `[]byte(s)`, `string(b)` | O(length) | copies |

The surprises for Python programmers are in the second row (slicing is free) and in the fourth (`s[1:]` is the O(1) version of `pop(0)`, with a catch that [lesson 06](06_stacks_queues_and_deques.md) explains).

The example counts steps for the two ways to find the last of `n` sorted numbers:

```text
n =    1000: scan    1000 steps, binary search 11 steps
n = 1000000: scan 1000000 steps, binary search 21 steps
```

**What just happened:** a thousand times more data made the scan a thousand times longer. Binary search needed ten more steps. That's what Big-O describes: how the work grows, not how long one step takes.

## 2. Check it with a stopwatch

A benchmark is a function in a file that ends in `_test.go` (the lesson on [testing](../02-intermediate/06_testing_benchmarks_and_fuzzing.md) explains them). `for b.Loop()` (since Go 1.24) repeats its body until the time is long enough to be measured:

```go
b.Run(fmt.Sprintf("front/n=%d", n), func(b *testing.B) {
	for b.Loop() {
		var s []int
		for i := range n {
			s = slices.Insert(s, 0, i)
		}
	}
})
```

Run it with `go test -bench Fill ./examples/d01...`. My results from 30 December 2026, on the author's machine:

| Fill a slice with `n` values | n = 10,000 | n = 20,000 | n = 40,000 |
|---|---|---|---|
| `append` at the end | 0.05 ms | 0.10 ms | 0.24 ms |
| `slices.Insert(s, 0, x)` at the front | 5.9 ms | 26 ms | 122 ms |

**What just happened:** twice the data took about twice the time at the end, and more than four times the time at the front. That's O(n) against O(n²). At 40,000 values, the difference is already a factor of 500.

The second benchmark asks "is this number in the collection?" (`-bench Lookup`):

| One lookup | n = 8 | n = 1,000 | n = 100,000 |
|---|---|---|---|
| `slices.Contains`, O(n) | 6 ns | 221 ns | 20,580 ns |
| `slices.BinarySearch`, O(log n) | 6 ns | 45 ns | 97 ns |
| `map[int]bool`, O(1) | 7 ns | 8 ns | 18 ns |

With 8 values all three are equally fast. Big-O decides for large `n` only. So don't build a map to search in five values.

## 3. A solution in LeetCode's format

Choose "Go" in LeetCode's editor, and you get an empty function. No class, no `self`, no `package` line. This is a complete solution of [Two Sum](https://leetcode.com/problems/two-sum/) (Easy):

```go
func twoSum(nums []int, target int) []int {
	seen := map[int]int{} // value -> index
	for i, n := range nums {
		if j, ok := seen[target-n]; ok {
			return []int{j, i}
		}
		seen[n] = i
	}
	return nil
}
```

```text
[0 1]
[0 1]
[]
```

**What just happened:** for each number the map answers "have I seen the missing part?". The output shows `[2 7 11 15]` with target 9, `[3 3]` with 6, and `[3]` with 6. The lookup comes before `seen[n] = i`. The other way round, the single 3 would find itself.

What you should know about the format:

- **Names start with a small letter**, and the types are plain: `[]int`, `string`, `[][]byte`. Results are `int`, so there are no casts as in Rust.
- **Imports** go above the function, helper functions and types next to it. Avoid package variables that keep a state, because a judge may call your function many times in one process.
- **In-place problems** have no result, for example `func moveZeroes(nums []int)`. You change the values in `nums`. An `append` inside the function wouldn't reach the caller.
- **Design problems** ("design a class") use a struct, a function `Constructor` and methods with pointer receivers. The template calls the receiver `this`. Go programmers use a short name instead, and `staticcheck` complains: `don't use generic names such as "this" or "self" (ST1006)`. You may rename it.

**Which Go version is it?** On 30 December 2026, LeetCode's public API answered **Go 1.27**, plus two versions of the package [`gods`](https://pkg.go.dev/github.com/emirpasic/gods/v2) (v1.18.1 and v2.0.0-alpha), which contains sorted maps, heaps and more. You can ask it yourself:

```console
$ curl -s https://leetcode.com/graphql -H 'Content-Type: application/json' \
    -d '{"query": "{ question(titleSlug: \"two-sum\") { envInfo } }"}'
... "golang": ["Go", "<p><code>Go 1.27</code></p> ... Support ... gods@v1.18.1 ... gods/v2@v2.0.0-alpha ... library.</p>"] ...
```

So `min` and `max`, the packages `slices` and `maps`, and `for i := range n` are all available there. Another judge may run an older version. `fmt.Println(runtime.Version())` tells you.

## 4. Lists and trees in one line

LeetCode defines two types for you. They stand as a comment above the function:

```go
type ListNode struct {
	Val  int
	Next *ListNode
}

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}
```

In Rust, a tree node is `Option<Rc<RefCell<TreeNode>>>`. In Go, it's a pointer, and `nil` means "no node".

For local tests you want to write a list as `1, 2, 3` and a tree as LeetCode does: level by level, with `null` for a missing child. Two small functions do that:

```go
func list(values ...int) *ListNode {
	head := &ListNode{} // a helper node in front of the first one
	last := head
	for _, v := range values {
		last.Next = &ListNode{Val: v}
		last = last.Next
	}
	return head.Next
}
// ...
root := next()
for len(waiting) > 0 {
	node := waiting[0]
	waiting = waiting[1:]
	node.Left = next()
	node.Right = next()
}
return root
```

```text
1 2 [1 2 3] []
3 9 15 [9 3 15 20 7]
```

**What just happened:** `list(1, 2, 3)` built three nodes, and `values(head)` turned them back into a slice, which you can print and compare. `tree(3, 9, 20, nil, nil, 15, 7)` built the tree below. `next()` creates a node from the next value and puts it into the queue `waiting`. Each node in the queue then gets its two children. Both functions are in `examples/d01_complexity_and_dsa_in_go/main.go`. Copy them into your own test files.

```mermaid
flowchart TD
    A["3"] --> B["9"]
    A --> C["20"]
    B --> N1["nil"]
    B --> N2["nil"]
    C --> D["15"]
    C --> E["7"]
```

A good routine: one folder per problem with a `.go` file and a `_test.go` file. The examples from the problem page become a table test. Add an empty input, a single value, equal values and the largest allowed values. Only then paste the function. The exercises of this section are built this way.

## 5. `int` has 64 bits

```go
big := math.MaxInt32
fmt.Println(big+1, 100_000*100_000)
small := int32(math.MaxInt32)
small++
fmt.Println(small)

best := math.MaxInt // "infinity" for a minimum
fmt.Println(best+1 < 0)
```

```text
2147483648 10000000000
-2147483648
true
```

**What just happened:** on a 64-bit machine, `int` goes up to about 9.2 · 10¹⁸. Problems with 32-bit limits can't overflow it so easily, and the sum of 100,000 numbers of size 10⁹ fits. So use `int` everywhere, and `int32` only if a problem asks for it.

If a value does get too large, Go wraps around in silence. There's no panic and no debug mode that finds it. Two places need care:

- **"Infinity".** `math.MaxInt` is the usual start value for a minimum. But `math.MaxInt + 1` is a huge negative number, and `min` would take it. In shortest-path code, check for "not reached yet" before you add, or use a smaller value such as `math.MaxInt / 2`.
- **Products modulo 1,000,000,007.** Two factors below the modulus fit into 64 bits, three don't. Take `%` after **every** multiplication:

```go
const mod = 1_000_000_007
x := mod - 1
fmt.Println(x*x%mod, x*x > 0)
fmt.Println(x*x*x > 0) // three factors are too many
```

```text
1 true
false
```

Go never mixes integer types on its own. If a template gives you an `int32` or `int64`, convert it:

```console
invalid operation: total += k (mismatched types int and int32)
```

And stay away from `uint` for indexes and lengths. With `int`, the loop `for i := n - 1; i >= 0; i--` ends. With `uint`, `i >= 0` is always true. You know this problem from `usize` in Rust. Go doesn't have it as long as you use `int`.

## 6. Division and remainder

```go
fmt.Println(-7/2, -7%2, 7/-2, 7%-2)
const n = 5
i := -1
fmt.Println(i%n, (i%n+n)%n)
```

```text
-3 -1 -3 1
-1 4
```

**What just happened:** Go cuts towards zero, as Rust and C do. Python rounds down: `-7 // 2` is -4 and `-7 % 2` is 1. For positive numbers there's no difference. With negative numbers there are two:

- An index that runs in a circle needs `(i%n + n) % n`. In Python, `i % n` is enough.
- Remainders as map keys: -1 and 4 are the same remainder modulo 5, but Go gives you two different keys. [Lesson 05](05_maps_and_sets.md) has an exercise about this.

For positive numbers, `(a + b - 1) / b` rounds up. And `lo + (hi-lo)/2` is the middle of a range. With 64 bits, `(lo+hi)/2` can't overflow for indexes, but the first form is safe in every language.

## 7. The small helpers that Python has

```go
a, b := 3, -8
fmt.Println(min(a, b), max(a, b, 5), abs(b))
s := []int{4, 1, 9}
fmt.Println(slices.Min(s), slices.Max(s))
fmt.Println(math.Sqrt(2), int(math.Pow(3, 4)))
```

```text
-8 5 8
1 9
1.4142135623730951 81
```

**What just happened:** `min` and `max` have been built in since Go 1.21. They take single values. For a slice use `slices.Min`, which panics if the slice is empty. If you mix them up, the compiler tells you:

```console
invalid argument: []int{…} (value of type []int) cannot be ordered
```

`math.Abs`, `math.Pow` and `math.Sqrt` work only with `float64`. For whole numbers write your own `abs` (four lines). `math.Pow` is exact only up to about 2⁵³, so exercise 5 lets you write a better power function. For `sum`, `Counter`, `zip` and comprehensions, write a loop.

## 8. Recursion may go deep

```go
func depth(n int) int {
	if n == 0 {
		return 0
	}
	return 1 + depth(n-1)
}
```

```text
1000000
```

**What just happened:** a recursion one million calls deep simply worked. Python stops at 1,000 calls by default, and a Rust thread has a stack of fixed size. A Go stack starts small and [grows as needed](https://pkg.go.dev/runtime/debug#SetMaxStack), up to 1 GB on a 64-bit system. So you can write depth-first search recursively, even on a list or grid with 100,000 nodes. A recursion without an end still stops the program:

```console
runtime: goroutine stack exceeds 1000000000-byte limit
fatal error: stack overflow
```

No `recover` can catch this. If a judge reports a memory error for a recursive solution, look for a missing base case first.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| shape of a solution | method of `class Solution` | function in `impl Solution` | plain function |
| integer type | `int`, no limit | mostly `i32`, indexes `usize` | `int`, 64 bits |
| overflow | impossible | panics in debug, wraps in release | always wraps |
| infinity | `float("inf")` | `i32::MAX` | `math.MaxInt` |
| `-7 / 2` in whole numbers | `-7 // 2` is -4 | -3 | -3 |
| index from a remainder | `i % n` | `i.rem_euclid(n)` | `(i%n + n) % n` |
| smaller of two | `min(a, b)` | `a.min(b)` | `min(a, b)` |
| list node | `Optional[ListNode]` | `Option<Box<ListNode>>` | `*ListNode` |
| tree node | `Optional[TreeNode]` | `Option<Rc<RefCell<TreeNode>>>` | `*TreeNode` |
| deep recursion | 1,000 calls by default | fixed stack of the thread | up to 1 GB of stack |
| local test | `assert` | `#[test]` with `assert_eq!` | `if got != want { t.Errorf(…) }` |

**The shift from Python.** You lose the big toolbox (`Counter`, `heapq`, `bisect`, `itertools`, slicing with steps), so a Go solution is usually longer. You get speed and types in return. Watch the two silent differences: numbers wrap around, and remainders can be negative.

**The shift from Rust.** Much of the work with types is gone: no `as usize`, no `Option<Rc<RefCell<…>>>`, no borrow checker in a tree. In exchange, a `nil` pointer panics when the program runs, two slices may share memory without a warning, and overflow is always silent. Your tests have to find these.

## Visualize it

Read the limits of a problem before you think about a solution. They tell you which running time is expected:

```mermaid
flowchart TD
    A["largest n in the<br/>problem statement"] --> B{"How large?"}
    B -- "up to 20" --> C["O(2^n)<br/>all subsets, backtracking"]
    B -- "up to 500" --> D["O(n^3)<br/>three loops, interval DP"]
    B -- "up to 5,000" --> E["O(n^2)<br/>two loops, grid DP"]
    B -- "up to 1,000,000" --> F["O(n log n) or O(n)<br/>sort, map, window, heap"]
    B -- "larger" --> G["O(log n) or O(1)<br/>binary search, formula"]
```

**Reading the diagram:** a judge gives you a few seconds, and a simple step takes about a nanosecond in Go. So a program with 10⁸ steps is safe, one with 10¹⁰ isn't. With n = 100,000, two nested loops make 10¹⁰ steps, and you need a better idea before you write any code. These are rules of thumb, not promises.

## Common mistakes

- **Using `slices.Contains` inside a loop.** That's O(n²) in one harmless line. → Build a `map[T]bool` first.
- **Building a list with `slices.Insert(s, 0, x)`.** Each call moves everything. → `append`, then `slices.Reverse` once at the end.
- **Adding to `math.MaxInt`.** It becomes negative, and `min` picks it. → Check first, or use `math.MaxInt / 2`.
- **Multiplying three values before the modulo.** The result wraps around and is wrong without any message. → `a * b % mod * c % mod`.
- **Reading `slices.Max` of an empty slice.** It panics. → Check the length, or loop with a start value.
- **Leaving a debug import in the code.** `"fmt" imported and not used` is a compile error, on LeetCode as well. → Delete the import with the last `Println`.

## Interview corner

**Q1. Why is `append` O(1) although it sometimes copies the entire slice?**

<details><summary>Answer</summary>

The cost is amortized. When the array is full, `append` allocates a larger one, about twice the size for small slices and about 1.25 times for large ones. Because the size grows by a factor, copies become rarer as the slice grows, and all copies together cost O(n) for n appends. A single call can be O(n). With `make([]T, 0, n)` you avoid the copies if you know the size.
</details>

**Q2. The input has 100,000 numbers. Is an O(n²) solution acceptable?**

<details><summary>Answer</summary>

No. That would be 10¹⁰ steps, which is ten seconds or more even in a fast language. Look for O(n log n) or O(n): sort first, use a map, two pointers, a sliding window or a heap. For n = 5,000, O(n²) means 25 million steps and is fine.
</details>

**Q3. Map or binary search: which one is better for lookups?**

<details><summary>Answer</summary>

A map gives O(1) on average and handles inserts and deletes well. Binary search needs a sorted slice, takes O(log n), uses no extra memory and also answers questions about order: the next larger value, the number of values in a range. For very few elements a simple scan is as fast as both. If the data changes often and order matters, you need a tree or a heap.
</details>

**Q4. What happens on integer overflow in Go?**

<details><summary>Answer</summary>

The value wraps around, and the program goes on. The specification defines this for signed and unsigned integers, so it isn't undefined behaviour as in C, and there's no panic as in Rust's debug build. Constant expressions are the exception: the compiler rejects a constant that doesn't fit. To detect overflow, check before the operation or calculate in a larger type. `math/bits` and `math/big` help in special cases.
</details>

**Q5. How do you represent a missing child in a binary tree in Go, and what does that mean for your code?**

<details><summary>Answer</summary>

With a nil pointer: `Left *TreeNode` is `nil` if there's no left child. Recursive functions start with `if node == nil { return … }`, and then the rest needs no more checks. Reading `node.Val` of a nil pointer panics with "invalid memory address or nil pointer dereference". The compiler doesn't warn you.
</details>

**Q6. Can a recursive solution overflow the stack in Go?**

<details><summary>Answer</summary>

It takes much longer than in most languages. A goroutine starts with a few kilobytes of stack, and the runtime moves it to a larger one when needed, up to 1 GB on 64-bit systems. A recursion depth of a million is no problem. An endless recursion ends with `fatal error: stack overflow`, which can't be recovered. The memory for the stack still counts, so a recursion of depth n needs O(n) space.
</details>

## Exercises

Open `code/exercises/d01_complexity_and_dsa_in_go/exercises.go`. The functions have LeetCode's names and types, so you can paste each solution there after the local tests pass. All tests fail at the start.

### Exercise 1 — number of good pairs (easy)

`numIdenticalPairs(nums)` counts the pairs of positions `i < j` with equal values ([LeetCode 1512](https://leetcode.com/problems/number-of-good-pairs/), Easy). Two loops are obvious. Do it with one.

<details><summary>Solution</summary>

```go
func numIdenticalPairs(nums []int) int {
	seen := map[int]int{} // value -> how often so far
	pairs := 0
	for _, n := range nums {
		pairs += seen[n] // n makes a pair with every earlier n
		seen[n]++
	}
	return pairs
}
```
A missing value reads as 0, so the first occurrence adds nothing. O(n) time instead of O(n²), and O(n) memory for the map.
</details>

### Exercise 2 — a binary number in a list (easy)

Each node of a linked list holds one binary digit, the highest one first. `getDecimalValue(head)` returns the number ([LeetCode 1290](https://leetcode.com/problems/convert-binary-number-in-a-linked-list-to-integer/), Easy).

<details><summary>Solution</summary>

```go
func getDecimalValue(head *ListNode) int {
	value := 0
	for n := head; n != nil; n = n.Next {
		value = value*2 + n.Val
	}
	return value
}
```
This `for` line is the standard walk through a list. Multiplying by 2 moves the digits so far one place to the left. You don't need to know the length first.
</details>

### Exercise 3 — time limit exceeded (medium)

`containsNearbyDuplicate(nums, k)` says whether two equal values are at most `k` positions apart ([LeetCode 219](https://leetcode.com/problems/contains-duplicate-ii/), Easy). The given code is correct, but the last test has 400,000 numbers and a limit of 2 seconds. Make it O(n).

<details><summary>Solution</summary>

```go
func containsNearbyDuplicate(nums []int, k int) bool {
	last := make(map[int]int, len(nums)) // value -> its latest index
	for i, n := range nums {
		if j, ok := last[n]; ok && i-j <= k {
			return true
		}
		last[n] = i
	}
	return false
}
```
Only the latest position of each value matters, because it's the closest one. Without `ok`, a value that you see for the first time would look like a duplicate of index 0.
</details>

### Exercise 4 — reverse the digits (medium)

`reverse(x)` reverses the decimal digits of `x` and keeps the sign. If the result doesn't fit into a signed 32-bit number, return 0 ([LeetCode 7](https://leetcode.com/problems/reverse-integer/), Medium). Work with numbers, not with strings.

<details><summary>Solution</summary>

```go
func reverse(x int) int {
	out := 0
	for x != 0 {
		out = out*10 + x%10 // x%10 is negative if x is negative
		x /= 10
	}
	if out < math.MinInt32 || out > math.MaxInt32 {
		return 0
	}
	return out
}
```
Because Go's `%` keeps the sign, negative numbers need no special case. In Python, this loop would fail for them. A reversed 32-bit number always fits into 64 bits, so one check at the end is enough. If the problem forbids 64-bit numbers, check `out` against `math.MaxInt32 / 10` before each multiplication.
</details>

### Exercise 5 — a power in 31 steps (medium)

`myPow(x, n)` returns `x` to the power of `n` without `math.Pow` ([LeetCode 50](https://leetcode.com/problems/powx-n/), Medium). `n` may be negative and larger than two billion, so a loop with `n` steps is too slow. Use xⁿ = (x²)ⁿᐟ² for an even `n`.

<details><summary>Solution</summary>

```go
func myPow(x float64, n int) float64 {
	if n < 0 {
		x, n = 1/x, -n
	}
	out := 1.0
	for n > 0 {
		if n%2 == 1 {
			out *= x
		}
		x *= x
		n /= 2
	}
	return out
}
```
Each round halves `n`, so it takes O(log n) steps. With a 32-bit integer, `-n` would overflow for the smallest value. With Go's `int` it's fine.
</details>

### Exercise 6 — count modulo a prime (hard)

Count the strings of `n` digits that have an even digit at every even position and a prime digit at every odd position ([LeetCode 1922](https://leetcode.com/problems/count-good-numbers/), Medium). `n` goes up to 10¹⁵, so the answer is asked modulo 1,000,000,007. Find the formula first. Then reuse the idea of exercise 5.

<details><summary>Solution</summary>

```go
func countGoodNumbers(n int64) int {
	const mod = 1_000_000_007
	power := func(base, exp int64) int64 {
		out := int64(1)
		for exp > 0 {
			if exp%2 == 1 {
				out = out * base % mod
			}
			base = base * base % mod
			exp /= 2
		}
		return out
	}
	even := (n + 1) / 2 // positions 0, 2, 4, ...
	odd := n / 2
	return int(power(5, even) * power(4, odd) % mod)
}
```
There are five even digits (0, 2, 4, 6, 8) and four prime digits (2, 3, 5, 7), so the answer is 5 to the number of even positions times 4 to the number of odd ones. Every product has two factors below the modulus and one `%` right after it. That's the rule of section 5.
</details>

## Recap

- Slices, maps and structs do nearly everything. Slicing and `append` are O(1), inserting and deleting in the middle is O(n).
- A map lookup is O(1) on average, a scan is O(n). For a handful of values it makes no difference.
- A LeetCode solution in Go is a plain function. Design problems use a struct with `Constructor`.
- LeetCode ran Go 1.27 on 30 December 2026. `runtime.Version()` tells you what it is today.
- `int` has 64 bits and wraps around in silence. Watch `math.MaxInt + 1` and products modulo 10⁹ + 7.
- `/` and `%` cut towards zero, so remainders can be negative.
- The largest `n` in the problem tells you which running time you need.

## Go deeper

- [08-dsa, lesson 01 — Complexity analysis](../../08-dsa/01_complexity_analysis.ipynb) — Big-O from scratch, with recursion trees; [How to practice](../../08-dsa/00_how_to_practice.md) describes a routine for each problem.
- [Big-O of Python's built-ins](../../01-python/04-data-structures/01_big_o_for_python_builtins.ipynb) — the same table for the other language you use.
- [Integer overflow in the specification](https://go.dev/ref/spec#Integer_overflow) and [integer operators](https://go.dev/ref/spec#Integer_operators) — short and exact, with a table for negative remainders.
- [More predictable benchmarking with testing.B.Loop](https://go.dev/blog/testing-b-loop) — why the loop in section 2 looks like that.
- [Package container/heap](https://pkg.go.dev/container/heap) and [container/list](https://pkg.go.dev/container/list) — the two containers of the standard library that you'll need in DSA.
- [Go 1.21 release notes](https://go.dev/doc/go1.21) — the version that brought `min`, `max`, `clear` and the packages `slices`, `maps` and `cmp`.
- LeetCode, in this order: [Running Sum of 1d Array](https://leetcode.com/problems/running-sum-of-1d-array/) (Easy) · [Contains Duplicate](https://leetcode.com/problems/contains-duplicate/) (Easy) · [Fibonacci Number](https://leetcode.com/problems/fibonacci-number/) (Easy) · [Palindrome Number](https://leetcode.com/problems/palindrome-number/) (Easy) · [Product of Array Except Self](https://leetcode.com/problems/product-of-array-except-self/) (Medium).

**Next:** [lesson 02 — Slices and sorting for DSA](02_slices_and_sorting_for_dsa.md).
