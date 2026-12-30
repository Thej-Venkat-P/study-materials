# Stacks, queues and deques — one slice, three ways to use it

**13 · Go › Data structures · Lesson 06** · ~80 min · Level: Core · Prerequisites: [Slices and sorting for DSA](02_slices_and_sorting_for_dsa.md), [Maps and sets](05_maps_and_sets.md), [Stacks, queues and monotonic structures](../../08-dsa/09_stacks_queues_and_monotonic_structures.ipynb) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d06...`
> **Check your exercises:** `go test ./exercises/d06...`, one exercise only: `go test ./exercises/d06... -run TestEvalRPN` · solutions in `code/solutions/d06_stacks_queues_and_deques/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Use a slice as a stack: push, peek, pop, "while not empty".
- Store more than one thing per entry, such as the minimum so far.
- Use a slice as a queue with `q = q[1:]`, and say what happens to the memory.
- Write a ring buffer: a queue with two ends that reuses its places.
- Walk a graph or grid level by level.
- Recognise "the next larger value" and "the maximum of each window", and solve both in O(n) with a monotonic stack or deque.

## Big picture

A **stack** gives you the newest element first, like a pile of plates. A **queue** gives you the oldest first, like the line at a bakery. A **deque** (say "deck") is open at both ends.

All three are only rules about where you add and where you take. In Go you take a slice and follow the rule. The compiler doesn't check it, so choose clear variable names.

| Structure | Add | Take | Typical problems |
|---|---|---|---|
| stack | end | end | brackets, undo, expressions, depth-first search, "next larger" |
| queue | end | front | breadth-first search, tasks in order, simulation |
| deque | both | both | maximum of each window, 0-1 shortest paths |

There's no `Stack` or `Queue` in the standard library. `container/list` is a doubly linked list and can do all of it, but it's slower and stores `any`. [Channels](../02-intermediate/03_goroutines_and_channels.md) look like queues, but they're made for goroutines that talk to each other. In an algorithm that runs in one goroutine, use a slice.

## 1. A slice is a stack

```go
var st []int
st = append(st, 10) // push
st = append(st, 20, 30)
top := st[len(st)-1] // peek
st = st[:len(st)-1]  // pop
fmt.Println(top, st)
for len(st) > 0 { // until it's empty
	fmt.Print(st[len(st)-1], " ")
	st = st[:len(st)-1]
}
```

```text
30 [10 20]
20 10 
```

**What just happened:** pushing is `append`, and popping only shortens the slice. Both are O(1). The places behind the end stay allocated, so the next push needs no new memory.

Reading and removing are two steps in Go. The bug that everybody writes once is to forget the second one, and then the loop never ends. The other common bug is to peek into an empty stack:

```console
panic: runtime error: index out of range [-1]
```

So the check `len(st) > 0` always comes first: `for len(st) > 0 && st[len(st)-1] < v`. Go evaluates `&&` from left to right and stops as soon as the result is clear.

If the stack holds pointers and lives for a long time, set the place to `nil` before you shorten: `st[len(st)-1] = nil`. Otherwise the old object stays reachable behind the end. In a short algorithm, that doesn't matter.

## 2. Entries that know more

[Min Stack](https://leetcode.com/problems/min-stack/) (Medium) asks for a stack that also returns its smallest value in O(1). Don't search for the minimum. Store it with each entry:

```go
type MinStack struct {
	entries []entry
}

type entry struct{ value, min int }

func Constructor() MinStack { return MinStack{} }

func (s *MinStack) Push(value int) {
	e := entry{value, value}
	if len(s.entries) > 0 {
		e.min = min(value, s.GetMin())
	}
	s.entries = append(s.entries, e)
}
```

```text
3 3
5 5
```

**What just happened:** after pushing 5, 3, 8, 3, the minimum is 3 and the top is 3. After three pops only the 5 is left, and its entry has remembered 5 as the minimum. Nothing had to be recalculated, because a stack always returns to an earlier state.

A small struct per entry solves many stack problems: value and minimum, a letter and how often it was repeated, a node and its depth.

## 3. A slice as a queue

Taking from the front is `q[0]`, then `q = q[1:]`. It's O(1), because only the header changes. In Python, `a.pop(0)` moves all other elements.

```go
q := make([]int, 0, 4)
q = append(q, 1, 2, 3, 4)
fmt.Println(q, len(q), cap(q))
front := q[0]
q = q[1:] // the place of the 1 is lost
fmt.Println(front, q, len(q), cap(q))
q = append(q, 5) // no room at the end, although only 3 of 4 places are used
fmt.Println(q, len(q), cap(q))
```

```text
[1 2 3 4] 4 4
1 [2 3 4] 3 3
[2 3 4 5] 4 6
3 values left, true that append moved more than 100,000 times
```

**What just happened:** `q[1:]` moved the start of the slice one place to the right. The capacity shrank from 4 to 3, since it counts from the start to the end of the array. The place of the 1 can't be reached any more. So the next `append` found no room and moved to a new array, although one place was unused.

The last line comes from a queue that takes in one value and gives out one, a million times. It never holds more than four values, and it still moves to a new array again and again.

Is that bad? Usually not. The new array contains only the values that are still waiting, so the memory **doesn't** grow without limit. Three things are worth knowing:

- **Memory comes back late.** Until the next move, values that you took out stay in the old array. For a queue of pointers to large objects, write `q[0] = nil` before `q = q[1:]`.
- **The queue produces garbage** at a steady rate: 16 to 32 bytes per step in the measurement below.
- **For a search** (BFS) that visits each node once, it's perfect. The entire queue is thrown away at the end anyway.

A variant without moving the start is an index: `for head := 0; head < len(q); head++`. You read `q[head]` and append at the end. All visited nodes stay in `q`, and you often want them as the result.

One value in, one value out, medians of seven runs on 31 December 2026, author's machine (`go test -bench Queue -benchmem ./examples/d06...`):

| Queue with | 4 values waiting | 10,000 values waiting | Garbage per step |
|---|---|---|---|
| slice, `q = q[1:]` | 7 ns | 5 ns | 16 to 32 bytes |
| ring buffer (section 4) | 9 ns | 9 ns | none |
| `container/list` | 19 ns | 25 ns | 48 bytes |
| `copy` everything one place down | 5 ns | 2,528 ns | none |

The simple slice is as fast as the ring buffer. The last row is what `pop(0)` does in Python: fine for four values, hopeless for 10,000.

## 4. A ring buffer

A deque needs a front that can also grow to the left. The solution is a ring: behind the last place of the buffer comes the first one again.

```go
type Deque[T any] struct {
	buf  []T
	head int // place of the front value
	size int
}
// ...
func (d *Deque[T]) at(i int) int { return (d.head + i) % len(d.buf) }
// ...
func (d *Deque[T]) PushBack(v T) {
	d.grow()
	d.buf[d.at(d.size)] = v
	d.size++
}

func (d *Deque[T]) PushFront(v T) {
	d.grow()
	d.head = (d.head - 1 + len(d.buf)) % len(d.buf)
	d.buf[d.head] = v
	d.size++
}
```

`[T any]` makes the type generic: `Deque[int]` holds numbers, `Deque[*TreeNode]` nodes. The lesson on [generics](../02-intermediate/01_generics.md) explains the details.

```text
[1 2 3 4] head 0 size 4
1 2
[5 0 3 4] head 2 size 3
[9 3 4 5 0 0 0 8] head 7 size 5
5 8 4 4
```

```mermaid
flowchart LR
    V3["third value,<br/>the back"] --> P0
    V0["free"] --> P1
    V1["first value,<br/>head points here"] --> P2
    V2["second value"] --> P3
    subgraph B["buffer after PushBack(5)"]
        P0["place 0: 5"]
        P1["place 1: free"]
        P2["place 2: 3"]
        P3["place 3: 4"]
    end
```

**What just happened:** after four pushes the buffer was full. Two pops at the front moved `head` to place 2. The 5 then went to `(2+2) % 4`, which is place 0. The order from front to back is 3, 4, 5, and it runs over the edge of the buffer.

`PushFront(9)` used the last free place. `PushFront(8)` found the buffer full, so `grow` made one of twice the size and copied the values into the right order. `PushFront` then stepped back from place 0 to place 7. The last line shows `PopBack` (5), the new front (8), the new back (4) and the size (4). Note the `+ len(d.buf)`: without it, `-1 % 8` would be -1 ([lesson 01](01_complexity_and_dsa_in_go.md#6-division-and-remainder)).

The complete type has about 60 lines in `examples/d06_stacks_queues_and_deques/deque.go`. This is how Rust's `VecDeque` works. Do you need it on LeetCode? Rarely. `append` and two slice expressions cover a deque that only grows at the back, as section 7 shows.

## 5. Level by level

Breadth-first search visits everything at distance 1, then everything at distance 2, and so on. In Go, the clearest form uses one slice per level instead of one queue:

```go
level := []int{start}
var out [][]int
for len(level) > 0 {
	out = append(out, level)
	var next []int
	for _, node := range level {
		for _, nb := range graph[node] {
			if !seen[nb] {
				seen[nb] = true // mark it when it enters the queue
				next = append(next, nb)
			}
		}
	}
	level = next
}
return out
```

```text
[[0] [1 2] [3 4] [5]]
```

**What just happened:** `level` holds all nodes at the current distance, `next` collects those one step further. The number of rounds is the distance, so you don't need to store it anywhere. There's no `q[1:]`, and storing `level` in the result is safe, because each round creates a new slice with `var next []int`.

A node is marked when it **enters** `next`, not when it's visited. Otherwise two neighbours could both add it. In a large grid, this mistake makes the queue explode.

Exercise 4 uses the same loop on a grid, with several starting points. For the idea behind it, see [graphs in 08-dsa](../../08-dsa/14_graphs_fundamentals.ipynb). [Lesson 10](10_graphs_and_union_find.md) covers graphs in Go.

## 6. The monotonic stack

For each day: how many days until a warmer one? ([Daily Temperatures](https://leetcode.com/problems/daily-temperatures/), Medium.) Two loops need O(n²). The idea for O(n): keep the days that are still **waiting** for a warmer one on a stack.

```go
func dailyTemperatures(temperatures []int) []int {
	out := make([]int, len(temperatures))
	var waiting []int // days without a warmer day so far
	for day, t := range temperatures {
		for len(waiting) > 0 && temperatures[waiting[len(waiting)-1]] < t {
			top := waiting[len(waiting)-1]
			waiting = waiting[:len(waiting)-1]
			out[top] = day - top
		}
		waiting = append(waiting, day)
	}
	return out
}
```

```text
[1 1 4 2 1 1 0 0]
```

**What just happened:** the temperatures were `[73 74 75 71 69 72 76 73]`. Follow the stack:

| Day | Temperature | Finds an answer for | Waiting afterwards (temperatures) |
|---|---|---|---|
| 0 | 73 | | 73 |
| 1 | 74 | day 0 | 74 |
| 2 | 75 | day 1 | 75 |
| 3 | 71 | | 75 71 |
| 4 | 69 | | 75 71 69 |
| 5 | 72 | days 4 and 3 | 75 72 |
| 6 | 76 | days 5 and 2 | 76 |
| 7 | 73 | | 76 73 |

The waiting days always get colder from bottom to top. That's why the stack is called **monotonic**. A new day only has to look at the top: if that one isn't colder, nobody below is either. Days 6 and 7 never found a warmer one and keep the 0 from `make`.

There's a loop inside a loop, but each day is pushed once and popped at most once. So it's O(n).

The stack holds **indexes**, not temperatures. From an index you get both the value and the distance.

| You look for | Pop while the top is | Order on the stack, bottom to top |
|---|---|---|
| next larger value | smaller than the new one | falling |
| next smaller value | larger than the new one | rising |
| previous larger value | smaller or equal; what remains on top is the answer | falling |
| previous smaller value | larger or equal; what remains on top is the answer | rising |

## 7. The monotonic deque

The maximum of every window of size `k` ([LeetCode 239](https://leetcode.com/problems/sliding-window-maximum/), Hard) works in the same way, except that old values also leave at the front:

```go
func maxSlidingWindow(nums []int, k int) []int {
	var out []int
	var dq []int // indexes; their values get smaller from front to back
	for i, v := range nums {
		for len(dq) > 0 && nums[dq[len(dq)-1]] <= v {
			dq = dq[:len(dq)-1] // smaller and older than v: never needed again
		}
		dq = append(dq, i)
		if dq[0] <= i-k {
			dq = dq[1:] // has left the window
		}
		if i >= k-1 {
			out = append(out, nums[dq[0]])
		}
	}
	return out
}
```

```text
[3 3 5 5 6 7]
```

**What just happened:** this ran on `[1 3 -1 -3 5 3 6 7]` with `k = 3`. A value that is smaller **and** older than the new one can never become the maximum again, so it's removed from the back. The front is then always the largest value of the window. When its index falls out of the window, it's removed from the front. Again, each index comes in once and goes out once: O(n), independent of `k`.

A plain slice serves as the deque here: `dq[:len(dq)-1]` at the back, `dq[1:]` at the front. New values only come in at the back, so no ring buffer is needed.

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| push | `st.append(x)` | `st.push(x)` | `st = append(st, x)` |
| peek | `st[-1]` | `st.last()`, an `Option` | `st[len(st)-1]` |
| pop | `x = st.pop()` | `st.pop()`, an `Option` | `x := st[len(st)-1]; st = st[:len(st)-1]` |
| while not empty | `while st:` | `while let Some(x) = st.pop()` | `for len(st) > 0 {` |
| queue: take | `q.popleft()` | `q.pop_front()` | `x := q[0]; q = q[1:]` |
| deque | `collections.deque` | `VecDeque` | slice; a ring buffer for `PushFront` |
| add at the front | `q.appendleft(x)` | `q.push_front(x)` | own type, or `container/list` |
| only the last k | `deque(maxlen=k)` | by hand | by hand |
| between threads | `queue.Queue` | `mpsc::channel` | a channel |

**The shift from Python.** There's no `deque`, and you don't miss it often: `q = q[1:]` is as cheap as `popleft`. Popping takes two steps, first read, then shorten. And `st[-1]` doesn't exist, so you write `st[len(st)-1]`.

**The shift from Rust.** `pop` in Rust returns an `Option` and forces you to think about the empty case. In Go you check `len` yourself, and a forgotten check is a panic when the program runs. In exchange, no borrow checker complains if you keep a pointer to an entry while you push. Be careful: after `append` has moved the slice, that pointer refers to the old array.

## Visualize it

Which structure does your problem want?

```mermaid
flowchart TD
    A{"What do you<br/>need next?"} -- "the newest open item" --> B["stack: append and<br/>st[:len(st)-1]"]
    A -- "the oldest item" --> C{"distance or levels<br/>asked?"}
    C -- "yes" --> D["one slice per level"]
    C -- "no" --> E["queue: append and q[1:]"]
    A -- "next larger or<br/>smaller neighbour" --> F["monotonic stack<br/>of indexes"]
    A -- "maximum of<br/>each window" --> G["monotonic deque<br/>of indexes"]
    A -- "add at both ends" --> H["ring buffer"]
    A -- "the smallest of all" --> I["heap"]
```

**Reading the diagram:** the question is always "which element do I need next?". If the answer is a matter of time (newest, oldest), it's a stack or a queue. If it's a matter of size, it's a monotonic structure for neighbours and a [heap](07_heaps_and_priority_queues.md) for the smallest of all.

## Common mistakes

- **Peeking or popping without checking `len`.** `index out of range [-1]`. → `len(st) > 0 &&` comes first in the condition.
- **Reading the top and forgetting to shorten.** The loop runs forever. → Write both lines together, always in the same order.
- **Taking the operands in the wrong order.** In `a - b`, `b` is on top of the stack. → Read `b` first, or read both and shorten by two.
- **Storing values in a monotonic stack** and then missing the distance. → Store indexes.
- **Marking nodes when they leave the queue.** Many of them are added several times. → Mark them when they enter.
- **Reusing one slice for all levels** with `next = next[:0]` while the result still refers to it. The levels overwrite each other. → `var next []int` in each round.
- **Forgetting what is still on the stack at the end.** In exercise 6, those bars have no end yet. → Add a last step with height 0, or loop once more over the rest.
- **Mixing up `<` and `<=` when popping.** It decides what happens with equal values. → Test an input with only equal numbers.

## Interview corner

**Q1. How do you implement a stack and a queue in Go?**

<details><summary>Answer</summary>

A stack is a slice: push with `append`, pop with `st = st[:len(st)-1]`, both O(1) (push amortized). A queue can be a slice too: `append` at the end and `q = q[1:]` at the front, also O(1). For a queue that lives long or needs both ends, use a ring buffer. `container/list` works, but allocates a node per element and stores `any`.
</details>

**Q2. Does `q = q[1:]` leak memory?**

<details><summary>Answer</summary>

Not without limit. The places in front can't be reached any more, but the array stays alive as a whole. When `append` runs out of room, it copies only the live elements into a new array, and the old one becomes garbage. Until then, removed elements are still referenced from the old array. With pointers to large objects, set `q[0] = nil` first. A queue that only drains never moves, so it keeps its array until the end.
</details>

**Q3. Build a queue from two stacks. What does it cost?**

<details><summary>Answer</summary>

One stack takes new elements. To take one out, look at the second stack. If it's empty, move everything over from the first, which reverses the order, and then pop. A single operation may cost O(n), but each element is moved only once, so it's O(1) amortized.
</details>

**Q4. What is a monotonic stack, and why is it O(n)?**

<details><summary>Answer</summary>

A stack whose values only fall (or only rise) from bottom to top. Before a new element is pushed, all elements that break the order are popped, and at this moment each of them has found its next larger (or smaller) value. Every element is pushed once and popped at most once, so all inner loops together have at most n rounds.
</details>

**Q5. When do you need recursion, and when a stack of your own?**

<details><summary>Answer</summary>

They can do the same. Recursion is shorter for trees and backtracking, and Go's stacks grow, so depth is rarely a problem. An explicit stack is better if you want to pause and go on later (iterators), if you need to look at the elements that are waiting, or if the depth could reach many millions.
</details>

**Q6. Could you use a channel as a queue for a breadth-first search?**

<details><summary>Answer</summary>

It would work with a large enough buffer, but it's a poor choice. Each operation takes a lock, the size must be fixed in advance, and an unexpected full or empty channel blocks forever. Channels hand values from one goroutine to another. Inside one goroutine, a slice is simpler and faster.
</details>

## Exercises

Open `code/exercises/d06_stacks_queues_and_deques/exercises.go`. The functions have LeetCode's names and types. All tests fail at the start.

### Exercise 1 — matching brackets (easy)

`isValid(s)` says whether every bracket is closed by the right kind and in the right order. `s` contains only `()[]{}` ([LeetCode 20](https://leetcode.com/problems/valid-parentheses/), Easy).

<details><summary>Solution</summary>

```go
func isValid(s string) bool {
	var expected []byte // the closing brackets that must come, the next one on top
	for i := range len(s) {
		switch c := s[i]; c {
		case '(':
			expected = append(expected, ')')
		case '[':
			expected = append(expected, ']')
		case '{':
			expected = append(expected, '}')
		default:
			if len(expected) == 0 || expected[len(expected)-1] != c {
				return false
			}
			expected = expected[:len(expected)-1]
		}
	}
	return len(expected) == 0
}
```
Pushing the bracket that you **expect** makes the check a simple comparison. Three cases must fail: a wrong bracket, a closing one too many (empty stack), and an opening one too many (something is left at the end).
</details>

### Exercise 2 — a calculator with a stack (medium)

In reverse Polish notation the operator follows its numbers: `2 1 + 3 *` is (2 + 1) · 3. `evalRPN(tokens)` returns the result. Division cuts towards zero ([LeetCode 150](https://leetcode.com/problems/evaluate-reverse-polish-notation/), Medium).

<details><summary>Solution</summary>

```go
func evalRPN(tokens []string) int {
	var st []int
	for _, tok := range tokens {
		switch tok {
		case "+", "-", "*", "/":
			a, b := st[len(st)-2], st[len(st)-1] // b is on top
			st = st[:len(st)-2]
			switch tok {
			case "+":
				a += b
			case "-":
				a -= b
			case "*":
				a *= b
			case "/":
				a /= b
			}
			st = append(st, a)
		default:
			n, _ := strconv.Atoi(tok) // the problem promises valid numbers
			st = append(st, n)
		}
	}
	return st[0]
}
```
Look at the token as a whole and not at its first character. "-2" is a number. Go's `/` already cuts towards zero. In Python you'd need `int(a / b)`.
</details>

### Exercise 3 — a queue of fixed size (medium)

`MyCircularQueue` holds at most `k` values and never allocates again ([LeetCode 622](https://leetcode.com/problems/design-circular-queue/), Medium). `EnQueue` and `DeQueue` report whether they succeeded, `Front` and `Rear` return -1 for an empty queue.

<details><summary>Solution</summary>

```go
type MyCircularQueue struct {
	buf  []int
	head int
	size int
}

func Constructor(k int) MyCircularQueue {
	return MyCircularQueue{buf: make([]int, k)}
}

func (q *MyCircularQueue) EnQueue(value int) bool {
	if q.IsFull() {
		return false
	}
	q.buf[(q.head+q.size)%len(q.buf)] = value
	q.size++
	return true
}

func (q *MyCircularQueue) DeQueue() bool {
	if q.IsEmpty() {
		return false
	}
	q.head = (q.head + 1) % len(q.buf)
	q.size--
	return true
}

func (q *MyCircularQueue) Front() int {
	if q.IsEmpty() {
		return -1
	}
	return q.buf[q.head]
}

func (q *MyCircularQueue) Rear() int {
	if q.IsEmpty() {
		return -1
	}
	return q.buf[(q.head+q.size-1)%len(q.buf)]
}

func (q *MyCircularQueue) IsEmpty() bool { return q.size == 0 }

func (q *MyCircularQueue) IsFull() bool { return q.size == len(q.buf) }
```
With `head` and `size`, a full and an empty queue are easy to tell apart. With `head` and `tail`, both look the same, and you'd have to leave one place unused.
</details>

### Exercise 4 — rotting oranges (medium)

In a grid, 0 is empty, 1 is a fresh orange and 2 a rotten one. Each minute, every rotten orange infects its four neighbours. `orangesRotting(grid)` returns the minutes until no fresh one is left, or -1 ([LeetCode 994](https://leetcode.com/problems/rotting-oranges/), Medium).

<details><summary>Solution</summary>

```go
func orangesRotting(grid [][]int) int {
	fresh := 0
	var rotten [][2]int // all rotten oranges start at the same time
	for r, row := range grid {
		for c, v := range row {
			switch v {
			case 1:
				fresh++
			case 2:
				rotten = append(rotten, [2]int{r, c})
			}
		}
	}
	minutes := 0
	for fresh > 0 && len(rotten) > 0 {
		var next [][2]int
		for _, p := range rotten {
			for _, d := range [4][2]int{{-1, 0}, {0, 1}, {1, 0}, {0, -1}} {
				r, c := p[0]+d[0], p[1]+d[1]
				if r < 0 || r >= len(grid) || c < 0 || c >= len(grid[r]) || grid[r][c] != 1 {
					continue
				}
				grid[r][c] = 2
				fresh--
				next = append(next, [2]int{r, c})
			}
		}
		rotten = next
		minutes++
	}
	if fresh > 0 {
		return -1
	}
	return minutes
}
```
A search with several starting points simply begins with all of them in the first level. Setting the cell to 2 is the "seen" mark. The condition `fresh > 0` ends the loop at the right minute, otherwise the last level would count one too many.
</details>

### Exercise 5 — the next greater number in a circle (medium)

`nextGreaterElements(nums)` returns, for each number, the next greater one to its right, or -1. After the last number, the search goes on at the first ([LeetCode 503](https://leetcode.com/problems/next-greater-element-ii/), Medium).

<details><summary>Solution</summary>

```go
func nextGreaterElements(nums []int) []int {
	n := len(nums)
	out := make([]int, n)
	for i := range out {
		out[i] = -1
	}
	var waiting []int // indexes without a greater number so far
	for i := range 2 * n {
		v := nums[i%n]
		for len(waiting) > 0 && nums[waiting[len(waiting)-1]] < v {
			out[waiting[len(waiting)-1]] = v
			waiting = waiting[:len(waiting)-1]
		}
		if i < n { // in the second round nobody new starts waiting
			waiting = append(waiting, i)
		}
	}
	return out
}
```
Walk round the circle twice, with `i%n` as the index. The second round only gives answers to those who are still waiting. The largest number never gets one and keeps its -1.
</details>

### Exercise 6 — the largest rectangle (hard)

`heights` describes a bar chart with bars of width 1. `largestRectangleArea(heights)` returns the area of the largest rectangle that fits into it ([LeetCode 84](https://leetcode.com/problems/largest-rectangle-in-histogram/), Hard). For each bar, ask: how far can a rectangle of this height reach to the left and to the right?

<details><summary>Solution</summary>

```go
func largestRectangleArea(heights []int) int {
	best := 0
	var st []int // indexes of bars, their heights grow from bottom to top
	for i := 0; i <= len(heights); i++ {
		h := 0 // an extra bar of height 0 at the end closes all rectangles
		if i < len(heights) {
			h = heights[i]
		}
		for len(st) > 0 && heights[st[len(st)-1]] >= h {
			height := heights[st[len(st)-1]]
			st = st[:len(st)-1]
			left := -1 // the next lower bar on the left
			if len(st) > 0 {
				left = st[len(st)-1]
			}
			best = max(best, height*(i-left-1))
		}
		st = append(st, i)
	}
	return best
}
```
A rectangle of a given height ends at the next lower bar on each side. The new bar `i` is the border on the right for every bar that it pops. The border on the left is the bar below on the stack, because everything between them was higher. The extra bar of height 0 makes sure that no bar remains without an answer. The index `len(heights)` is pushed at the very end and never read.
</details>

## Recap

- A stack is a slice: `append`, `st[len(st)-1]`, `st[:len(st)-1]`. Check `len` first.
- Entries may be structs that remember more, such as the minimum so far.
- `q = q[1:]` is O(1). It leaves places behind, and `append` moves to a new array from time to time. The memory stays limited.
- Set removed pointers to `nil` in queues and stacks that live long.
- A ring buffer reuses its places and grows at both ends. `(i + n) % n` keeps the index inside.
- For distances, use one slice per level, and mark nodes when they enter.
- Next larger or smaller neighbour: monotonic stack of indexes. Maximum of each window: monotonic deque. Both are O(n).

## Go deeper

- [08-dsa, lesson 09 — Stacks, queues and monotonic structures](../../08-dsa/09_stacks_queues_and_monotonic_structures.ipynb) — the patterns with pictures; [lesson 05 — Sliding window](../../08-dsa/05_sliding_window.ipynb) has the deque.
- [Stacks, queues and deques in Rust](../../09-rust/05-data-structures/07_stacks_queues_and_deques.md) — `VecDeque` and the same exercises.
- [Package container/list](https://pkg.go.dev/container/list) — a doubly linked list, for the cases in which you need to remove from the middle.
- [Go Slices: usage and internals](https://go.dev/blog/slices-intro) — the section "A possible gotcha" is about memory that stays alive.
- [Deque design in Rust's documentation](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) — a ring buffer with all operations; a good list if you want to extend yours.
- LeetCode, in this order: [Implement Queue using Stacks](https://leetcode.com/problems/implement-queue-using-stacks/) (Easy) · [Next Greater Element I](https://leetcode.com/problems/next-greater-element-i/) (Easy) · [Min Stack](https://leetcode.com/problems/min-stack/) (Medium) · [Decode String](https://leetcode.com/problems/decode-string/) (Medium) · [Daily Temperatures](https://leetcode.com/problems/daily-temperatures/) (Medium) · [Car Fleet](https://leetcode.com/problems/car-fleet/) (Medium) · [Design Circular Deque](https://leetcode.com/problems/design-circular-deque/) (Medium) · [Sliding Window Maximum](https://leetcode.com/problems/sliding-window-maximum/) (Hard) · [Basic Calculator](https://leetcode.com/problems/basic-calculator/) (Hard).

**Next:** [lesson 07 — Heaps and priority queues](07_heaps_and_priority_queues.md).
