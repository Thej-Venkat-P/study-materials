# Heaps and priority queues — always take the most important item next

**13 · Go › Data structures · Lesson 07** · ~75 min · Level: Core · Prerequisites: [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md), [Interfaces](../01-basics/07_interfaces.md), [Python heapq and priority queues](../../01-python/04-data-structures/05_heapq_and_priority_queues.ipynb), [Rust heaps](../../09-rust/05-data-structures/08_heaps_and_priority_queues.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d07...` · benchmarks: `go test -bench . -benchmem ./examples/d07...`
> **Check your exercises:** `go test ./exercises/d07...`, one exercise only: `go test ./exercises/d07... -run TestKClosest` · solutions in `code/solutions/d07_heaps_and_priority_queues/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Read a heap as a tree in a slice, and say what each operation costs.
- Write the five methods that `container/heap` asks for, and explain why there are two functions called `Pop`.
- Get a max-heap or any other order by changing `Less`.
- Write a generic heap of about 40 lines that needs neither `any` nor type assertions.
- Solve top-k, k-way merge and running-median problems.
- Change or remove an item in the middle with `heap.Fix` and `heap.Remove`.

## Big picture

A **priority queue** gives you the most important item next, whatever the order in which the items arrived. An emergency room works like this: the patient with the heart attack goes before the sprained ankle, even if the ankle came first.

You know the structure behind it, the **binary heap**, from Python and Rust. In Go the idea is the same, but you do more of the work yourself. The standard library brings the algorithm, and you bring the container:

| Question | Python `heapq` | Rust `BinaryHeap` | Go `container/heap` |
|---|---|---|---|
| Who stores the items? | your list | the heap | your slice type |
| What is on top? | the smallest | the largest | what your `Less` puts first |
| How do you change the order? | negate, or use a tuple | `Reverse`, or implement `Ord` | write another `Less` |
| What does it take to start? | `h = []` | `BinaryHeap::new()` | a type with five methods |

Those five methods cost a minute in every interview, so this lesson shows both ways: the standard package, and a small heap of your own.

## 1. A tree in a slice

A heap is a slice with one rule: **no item comes before its parent.** The parent of index `i` is at `(i-1)/2`, and the children are at `2*i+1` and `2*i+2`. The example pushes six numbers into a heap with the smallest on top:

```text
push 5 -> [5]
push 8 -> [5 8]
push 3 -> [3 8 5]
push 9 -> [3 8 5 9]
push 1 -> [1 3 5 9 8]
push 4 -> [1 3 4 9 8 5]
3 is under 1  4 is under 1  9 is under 3  8 is under 3  5 is under 4  
```

```mermaid
flowchart TD
    A["1<br/>index 0"] --> B["3<br/>index 1"]
    A --> C["4<br/>index 2"]
    B --> D["9<br/>index 3"]
    B --> E["8<br/>index 4"]
    C --> F["5<br/>index 5"]
```

**What just happened:** every new number was appended at the end and then changed places with its parent as long as it was smaller. The 1 moved up twice, from index 4 to index 1 to index 0. The final slice isn't sorted (9 stands before 8 and 5), but the smallest number is always at index 0.

`Pop` works in the other direction. It moves the last item to the top and lets it sink, each time swapping it with the smaller child. The tree has about log₂(n) levels, and that explains the costs:

| Operation | Cost |
|---|---|
| look at the top | O(1) |
| push, pop | O(log n) |
| build a heap from n items | O(n) |
| find any other item | O(n), a heap isn't made for searching |

## 2. `container/heap`: five methods

The package works with any type that satisfies its interface. [`heap.Interface`](https://pkg.go.dev/container/heap#Interface) asks for `Len`, `Less` and `Swap` (the interface of the older package `sort`), plus `Push` and `Pop`:

```go
// MinHeap is a heap of numbers, the smallest on top.
type MinHeap []int

func (h MinHeap) Len() int           { return len(h) }
func (h MinHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h MinHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }

// Push appends x. Only heap.Push calls it.
func (h *MinHeap) Push(x any) { *h = append(*h, x.(int)) }

// Pop removes the last value. Only heap.Pop calls it.
func (h *MinHeap) Pop() any {
	old := *h
	last := old[len(old)-1]
	*h = old[:len(old)-1]
	return last
}
```

```go
h := &MinHeap{5, 8, 3, 9, 1, 4}
heap.Init(h) // O(n), cheaper than six times Push
heap.Push(h, 2)
fmt.Println("top:", (*h)[0], "of", h.Len())
for h.Len() > 0 {
	fmt.Print(heap.Pop(h).(int), " ")
}
```

```text
top: 1 of 7
1 2 3 4 5 8 9 
```

**What just happened:** `heap.Init` turned an unordered slice into a heap. There is no function for looking at the top. You read index 0 yourself, and `(*h)[0]` needs the parentheses because `h` is a pointer.

Two details of the type are worth a closer look:

- **`Push` and `Pop` need pointer receivers.** They change the length, so they must change the caller's slice header and not a copy of it ([basics lesson 06](../01-basics/06_structs_methods_and_pointers.md)). `Len`, `Less` and `Swap` only read the header, so a value receiver is enough. As a result only `*MinHeap` satisfies the interface, and if you forget the `&`, the compiler complains:

```console
cannot use h (variable of slice type MinHeap) as heap.Interface value in argument to heap.Init: MinHeap does not implement heap.Interface (method Pop has pointer receiver)
```

- **Values travel as `any`.** The package is older than generics. So `heap.Pop(h)` returns an `any`, and you get the number back with `.(int)`. If you push the wrong type, the compiler can't help. `heap.Push(h, "4")` compiles and stops the program: `panic: interface conversion: interface {} is string, not int`.

## 3. Two functions called `Pop`

`heap.Pop(h)` and `h.Pop()` look alike and do different things. This is the most common mistake with this package:

```go
h := &MinHeap{1, 5, 3, 9}
fmt.Println("h.Pop():    ", h.Pop()) // the method: the last value
fmt.Println("heap.Pop(h):", heap.Pop(h))
h.Push(0) // the method: 0 stays at the end
fmt.Println(*h, "-> top is", (*h)[0])
```

```text
h.Pop():     9
heap.Pop(h): 1
[3 5 0] -> top is 3
```

**What just happened:** the **method** only shortens the slice. It gave us 9, the last value, although 1 was the smallest. The **function** first swaps the top with the last item, lets the new top sink, and then calls your method to cut off the end. In the same way, `h.Push(0)` appended the 0 and left it there, and now the heap is broken: 3 is on top of a 0.

```mermaid
sequenceDiagram
    participant You
    participant P as package heap
    participant H as your type MinHeap
    You->>P: heap.Pop(h)
    P->>H: Swap(0, n-1), the top goes to the end
    P->>H: Less and Swap, the new top sinks
    P->>H: h.Pop(), cut off the last item
    H-->>P: the smallest value
    P-->>You: the same value, as any
```

**The rule:** your code calls `heap.Push` and `heap.Pop`. Only the package calls the methods.

## 4. `Less` decides the order

"Smallest first" was our choice, not the package's. A max-heap only needs a different `Less`. And if your items are plain numbers, you can save three methods by embedding `sort.IntSlice`, a slice type that already has `Len`, `Less` and `Swap`:

```go
// maxHeap borrows Len and Swap from sort.IntSlice and turns Less around.
type maxHeap struct{ sort.IntSlice }

func (h maxHeap) Less(i, j int) bool { return h.IntSlice[i] > h.IntSlice[j] }
func (h *maxHeap) Push(x any)        { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *maxHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}
```

For structs with several criteria, `cmp.Or` returns the first comparison that isn't 0 (since Go 1.22):

```go
// waitingRoom: most urgent first; equally urgent patients in order of arrival.
type waitingRoom []patient

func (w waitingRoom) Len() int      { return len(w) }
func (w waitingRoom) Swap(i, j int) { w[i], w[j] = w[j], w[i] }
func (w waitingRoom) Less(i, j int) bool {
	a, b := w[i], w[j]
	return cmp.Or(cmp.Compare(b.urgency, a.urgency), cmp.Compare(a.arrived, b.arrived)) < 0
}
```

```text
largest: 9 8
Bob(5) Dan(5) Ada(2) Cleo(2) 
```

**What just happened:** `b.urgency` before `a.urgency` puts the high numbers first. Bob and Dan are equally urgent, and Bob arrived earlier. Without the second comparison their order would be up to chance: a heap isn't stable, so it doesn't keep the order of equal items. If that matters, store a running number and compare it last.

## 5. A generic heap of your own

The rest of this lesson uses a heap that works for every type. `[T any]` declares a **type parameter**, a placeholder for the item type ([intermediate lesson 01](../02-intermediate/01_generics.md) explains generics). The order comes in as a function:

```go
// Heap is a binary heap for any type. before(a, b) says whether a comes out before b.
type Heap[T any] struct {
	data   []T
	before func(a, b T) bool
}
```

```go
// Push adds v in O(log n).
func (h *Heap[T]) Push(v T) {
	h.data = append(h.data, v)
	i := len(h.data) - 1
	for i > 0 {
		parent := (i - 1) / 2
		if !h.before(h.data[i], h.data[parent]) {
			break
		}
		h.data[i], h.data[parent] = h.data[parent], h.data[i]
		i = parent
	}
}

// Pop removes and returns the first value in O(log n). The heap must not be empty.
func (h *Heap[T]) Pop() T {
	top, last := h.data[0], len(h.data)-1
	h.data[0] = h.data[last]
	clear(h.data[last:]) // don't keep a pointer alive behind the end
	h.data = h.data[:last]
	h.down(0)
	return top
}

// down moves the value at i to its place among the values below it.
func (h *Heap[T]) down(i int) {
	for {
		first := i
		for child := 2*i + 1; child <= 2*i+2 && child < len(h.data); child++ {
			if h.before(h.data[child], h.data[first]) {
				first = child
			}
		}
		if first == i {
			return
		}
		h.data[i], h.data[first] = h.data[first], h.data[i]
		i = first
	}
}
```

The file `heap.go` of the example also has `NewHeap`, `Len` and `Top`. Using it takes one line per order:

```go
low := NewHeap(cmp.Less[int], 5, 8, 3, 9, 1)
low.Push(2)
fmt.Println("smallest:", low.Pop(), low.Pop(), "next:", low.Top())

long := NewHeap(func(a, b string) bool { return len(a) > len(b) }, "go", "python", "rust")
fmt.Println("longest:", long.Pop())
```

```text
smallest: 1 2 next: 3
longest: python
```

**What just happened:** the compiler worked out `T` from the arguments, `int` for the first heap and `string` for the second. `Pop` returns a `T`, so no type assertion is needed, and pushing the wrong type doesn't compile.

There's a second gain. Wrapping an `int` into an `any` usually needs a small allocation, and `container/heap` does that for every number that goes in and out. The benchmark puts 10,000 numbers in and takes them all out (best of five runs with `-cpu 1`, 30 December 2026, on the author's machine):

```text sample
BenchmarkContainerHeap     1540181 ns/op    241912 B/op    19998 allocs/op
BenchmarkGenericHeap       1253718 ns/op     81952 B/op        2 allocs/op
BenchmarkSort               463483 ns/op     81920 B/op        1 allocs/op
```

The generic heap saved nearly all allocations, but only about a fifth of the time. The third line is the more useful one: if all values are there from the start and you need all of them in order, **sorting is much faster than a heap**. A heap pays off when items keep coming, or when you need only a few of them.

**Which one should you use?** On LeetCode both work (it runs Go 1.27 as of December 2026, according to its own editor settings). In an interview, use the one you can write without thinking. In a project with several queues, use a generic one. The standard library may get its own: a [generic heap](https://github.com/golang/go/issues/77397) was accepted in December 2026, first as an experiment in `golang.org/x/exp`.

## 6. The k largest

To keep the 3 largest of many numbers, use a heap with the **smallest** on top. That sounds backwards. But the top is the item that you throw away when something better comes along, so it must be the weakest of the current best.

```go
func largest(nums []int, k int) []int {
	h := NewHeap(cmp.Less[int]) // the k largest so far, the smallest of them on top
	for _, x := range nums {
		h.Push(x)
		if h.Len() > k {
			h.Pop()
		}
	}
	// ...
}
```

```text
[99 64 41]
```

**What just happened:** the heap never holds more than `k+1` numbers. The time is O(n log k) and the memory O(k), so it also works for a stream that doesn't fit into memory. For the 10 largest of 100,000 numbers, the benchmark took 2.4 ms with the heap and 5.9 ms with sorting. For the `k` smallest, turn it around: the largest on top.

## 7. Merging k sorted lists

Put the first item of every list into the heap. Take out the smallest, and push its successor from the same list.

```go
func merge(lists [][]int) []int {
	type head struct{ value, list, pos int }
	h := NewHeap(func(a, b head) bool { return a.value < b.value })
	for i, l := range lists {
		if len(l) > 0 {
			h.Push(head{l[0], i, 0})
		}
	}
	var out []int
	for h.Len() > 0 {
		x := h.Pop()
		out = append(out, x.value)
		if next := x.pos + 1; next < len(lists[x.list]) {
			h.Push(head{lists[x.list][next], x.list, next})
		}
	}
	return out
}
```

```text
[0 1 2 3 4 5 6 7 9]
```

**What just happened:** at any time the heap holds at most one item per list, and the smallest remaining number must be among them. So n numbers in k lists cost O(n log k). `list` and `pos` tell where the item came from. The same shape solves problems in which the "lists" exist only in your head, such as the rows of a sorted matrix. Exercise 5 is one of those.

## 8. Two heaps: the running median

The median is the number in the middle. Keep the smaller half in a heap with its **largest** on top, and the larger half in a heap with its **smallest** on top. The two tops are the neighbours of the middle.

```go
// Add takes one number: O(log n).
func (m *Median) Add(x int) {
	m.low.Push(x)
	m.high.Push(m.low.Pop()) // the largest of the small ones moves over
	if m.high.Len() > m.low.Len() {
		m.low.Push(m.high.Pop())
	}
}

// Value returns the median: O(1).
func (m *Median) Value() float64 {
	if m.low.Len() > m.high.Len() {
		return float64(m.low.Top())
	}
	return float64(m.low.Top()+m.high.Top()) / 2
}
```

```text
+5: 5  +15: 10  +1: 5  +3: 4  +8: 5  +7: 6  
```

**What just happened:** every number goes through both heaps. This detour saves you the question "which half does it belong to?", because after it everything in `low` is at most as large as everything in `high`. The last step makes sure that `low` has as many numbers as `high`, or one more. After 5, 15, 1 and 3 the halves are {1, 3} and {5, 15}, and the median is (3 + 5) / 2 = 4.

## 9. `Fix` and `Remove`: items that change

Neither `heapq` nor `BinaryHeap` lets you change an item in the middle in O(log n). `container/heap` does, if you know the item's index. The trick is that every item remembers its own place:

```go
func (q jobQueue) Swap(i, j int) {
	q[i], q[j] = q[j], q[i]
	q[i].index, q[j].index = i, j
}
func (q *jobQueue) Push(x any) {
	j := x.(*job)
	j.index = len(*q)
	*q = append(*q, j)
}
```

```go
backup.priority = 9
heap.Fix(q, backup.index) // O(log n)
heap.Remove(q, report.index)
```

```text
backup(9) mail(5) 
```

**What just happened:** `q` is a slice of pointers, so our variable `backup` and the heap refer to the same job. After the change, `heap.Fix` moved the job to its new place. `Remove` took out the report. Without `Fix` the new number would be in the job, but the job would stay where it was, and the heap would return items in a wrong order without any error.

Because every swap goes through your `Swap` method, that's the one place where the indexes have to be updated.

## 10. Dijkstra's queue: leave the old entries in

The shortest-path algorithm of Dijkstra always continues from the nearest town ([lesson 10](10_graphs_and_union_find.md) explains it). When it finds a shorter way to a town, that town's entry in the queue is out of date. You could repair it with `Fix`. Nearly everybody does something simpler: push a second entry and skip the old one later.

```go
for h.Len() > 0 {
	e := h.Pop()
	if e.km > best[e.town] {
		fmt.Printf("skip the old entry %+v\n", e)
		continue
	}
	// ...
}
```

```text
skip the old entry {km:4 town:1}
skip the old entry {km:6 town:3}
distances from town 0: [0 3 1 4]
```

**What just happened:** town 1 was first reached with 4 km and later with 3 km. The entry with 3 came out first. When the 4 followed, `best` already knew better. This is called **lazy deletion**. It makes the heap a little larger and spares you the bookkeeping of indexes.

## From Python and Rust

| Task | Python | Rust | Go (`container/heap`) | Go (`Heap[T]` of section 5) |
|---|---|---|---|---|
| new, smallest first | `h = []` | `BinaryHeap<Reverse<i32>>` | `h := &MinHeap{}` | `NewHeap(cmp.Less[int])` |
| build from a list | `heapify(a)` | `BinaryHeap::from(v)` | `heap.Init(h)` | `NewHeap(less, a...)` |
| push | `heappush(h, x)` | `h.push(x)` | `heap.Push(h, x)` | `h.Push(x)` |
| pop | `heappop(h)` | `h.pop()` gives an `Option` | `heap.Pop(h).(int)` | `h.Pop()` |
| look at the top | `h[0]` | `h.peek()` | `(*h)[0]` | `h.Top()` |
| largest first | `heappush(h, -x)` | the default | `Less` with `>` | `func(a, b int) bool { return a > b }` |
| priority plus data | tuple `(p, item)` | tuple or `Ord` | struct and `Less` | struct and a function |
| replace the top | `heapreplace(h, x)` | `*h.peek_mut().unwrap() = x` | `(*h)[0] = x; heap.Fix(h, 0)` | `Pop`, then `Push` |
| change an item in the middle | lazy deletion | lazy deletion | `heap.Fix(h, i)` | lazy deletion |
| empty heap | `IndexError` | `None` | panic: index out of range | panic: index out of range |

**The shift from Python.** You no longer negate numbers or build tuples to bend the order. You write down the order itself, as a comparison. In return, nothing works before the type has its methods. And there's no tie-breaking surprise: Python compares the second field of a tuple when the first is equal, and fails if that field can't be compared. Go compares only what your `Less` mentions.

**The shift from Rust.** In Rust the order belongs to the item type (`Ord`), so a second order needs a wrapper such as `Reverse`. In Go it belongs to the heap type or to the function you pass. Floats are no problem either: `<` works on `float64`. But the compiler won't warn you about NaN, for which every comparison is false. And an empty heap doesn't return an `Option`. It panics, so check `h.Len() > 0` first.

## Visualize it

Before you write a heap, ask what the problem really needs:

```mermaid
flowchart TD
    A["I need the smallest or largest items"] --> B{"are all items there<br/>from the start?"}
    B -- "yes" --> C{"how many do I need?"}
    C -- "one" --> D["one loop with min or max"]
    C -- "all, in order" --> E["slices.Sort"]
    C -- "k, much less than n" --> F["heap of size k"]
    B -- "no, more keep coming" --> G{"what do I ask for?"}
    G -- "the best one" --> H["one heap"]
    G -- "the middle" --> I["two heaps"]
    G -- "smallest and largest,<br/>or neighbours of x" --> J["sorted slice or a search tree"]
```

**Reading the diagram:** a heap is the answer on the paths where you need the best item again and again while the data changes, or a few items of very many. For everything else there is something simpler. The last box is the limit of a heap: it knows one end only.

## Common mistakes

- **Calling `h.Pop()` instead of `heap.Pop(h)`.** You get the last item of the slice, and it may even look right in a small test. → In your own code write `heap.` in front, always.
- **Value receivers for `Push` and `Pop`.** The code compiles, but every pushed item is lost, because `append` changes a copy of the header. → `func (h *MinHeap) Push(x any)`.
- **A slice that isn't a heap yet.** After `h := &MinHeap{5, 3, 1}` the top is 5. → Call `heap.Init(h)` once.
- **Changing an item without telling the heap.** The order is wrong from then on, without an error. → `heap.Fix(h, i)` right after the change.
- **Forgetting the index in `Swap`.** `Fix` then repairs the wrong place. → Update both indexes in `Swap`, and set the index in `Push`.
- **The wrong end on top in top-k.** For the k **largest** you need the **smallest** on top. → Ask: "which item do I throw away next?"
- **Popping from an empty heap.** `panic: runtime error: index out of range`. → Loop with `for h.Len() > 0`.
- **Giving away your slice.** `NewHeap(less, nums...)` and `MinHeap(nums)` reorder the caller's `nums`. → `slices.Clone(nums)` first, if the caller still needs it.
- **Expecting a sorted result from `fmt.Println(*h)`.** Only index 0 has a meaning. → Pop everything, or sort a copy.

## Interview corner

**Q1. How does a binary heap work, and what does it cost?**

<details><summary>Answer</summary>

It's a complete binary tree in a slice: the children of `i` are at `2i+1` and `2i+2`. No item comes before its parent, so the first item of the order is at index 0. Push appends and moves the item up, pop moves the last item to the top and lets it sink. Both walk one path of the tree, O(log n). Reading the top is O(1), and building from n items is O(n), because most items are near the bottom and sink only a few levels.
</details>

**Q2. Why does `container/heap` need `Push` and `Pop` methods when the package has functions with the same names?**

<details><summary>Answer</summary>

The package knows the algorithm but not your container. It can compare and swap items through `Less` and `Swap`, but it can't make your slice longer or shorter. So the methods do only that: append at the end, cut off the end. The functions do the ordering and call the methods.
</details>

**Q3. Why do `Push` and `Pop` have pointer receivers?**

<details><summary>Answer</summary>

Both change the length of the slice. With a value receiver they'd get a copy of the slice header, and the caller's header would stay as it was. `Len`, `Less` and `Swap` can have value receivers, since swapping changes only the shared array behind the header. Because two methods need the pointer, only `*MinHeap` satisfies `heap.Interface`.
</details>

**Q4. Find the k-th largest number in an array of n numbers. Which options do you have?**

<details><summary>Answer</summary>

Sort: O(n log n), one line, fine for most inputs. A heap of size k with the smallest on top: O(n log k) time and O(k) memory, works on streams. Quickselect: O(n) on average, but it needs the whole array and changes it. For small n, say that sorting is good enough. For a stream, the heap is the answer.
</details>

**Q5. How do you delete or update an item that isn't on top?**

<details><summary>Answer</summary>

Either let every item store its index, keep it up to date in `Swap`, and call `heap.Fix` or `heap.Remove`: O(log n). Or use lazy deletion: push the new version, and when an outdated item comes to the top, skip it. Lazy deletion needs a way to recognise old entries, for example a map with the current value, and it uses more memory.
</details>

**Q6. When is a heap the wrong choice?**

<details><summary>Answer</summary>

When you need all items in order and have them from the start: sorting is faster. When you need only one minimum: a loop is O(n). When you need both ends, the neighbours of a value, or a range: use a sorted slice or a balanced tree. When you search for a certain item: use a map.
</details>

**Q7. Is a heap stable, and how do you make it so?**

<details><summary>Answer</summary>

No. Two items with equal priority may come out in any order. Give every item a running number when it arrives and compare it last, `cmp.Or(cmp.Compare(b.prio, a.prio), cmp.Compare(a.seq, b.seq)) < 0`.
</details>

## Exercises

Open `code/exercises/d07_heaps_and_priority_queues/exercises.go`. Five of the six functions have the signature of a LeetCode problem, so you can paste them there together with your heap type. Try `container/heap` at least twice, so that the five methods become routine.

### Exercise 1 — last stone (easy)

`lastStoneWeight(stones)`: smash the two heaviest stones against each other. If they weigh the same, both are gone. Otherwise the difference remains as a new stone. Return the weight of the last stone, or 0 ([LeetCode 1046](https://leetcode.com/problems/last-stone-weight/), Easy).

<details><summary>Solution</summary>

```go
func lastStoneWeight(stones []int) int {
	h := &maxHeap{slices.Clone(stones)}
	heap.Init(h)
	for h.Len() > 1 {
		a, b := heap.Pop(h).(int), heap.Pop(h).(int)
		if a > b {
			heap.Push(h, a-b)
		}
	}
	if h.Len() == 0 {
		return 0
	}
	return h.IntSlice[0]
}
```
`maxHeap` is the type of section 4. Sorting again after every step would also work, but costs O(n log n) per step instead of O(log n).
</details>

### Exercise 2 — k-th largest of a stream (easy)

`KthLargest` with `Constructor(k, nums)` and `Add(val)`, which returns the k-th largest number so far ([LeetCode 703](https://leetcode.com/problems/kth-largest-element-in-a-stream/), Easy). Which number has to be on top?

<details><summary>Solution</summary>

```go
// KthLargest knows the k-th largest number of a stream. (LeetCode 703)
type KthLargest struct {
	k   int
	top *minHeap // the k largest numbers, the smallest of them on top
}

// Constructor starts with the numbers of nums.
func Constructor(k int, nums []int) KthLargest {
	h := KthLargest{k: k, top: &minHeap{}}
	for _, x := range nums {
		h.Add(x)
	}
	return h
}

// Add takes one more number and returns the k-th largest so far.
func (h *KthLargest) Add(val int) int {
	heap.Push(h.top, val)
	if h.top.Len() > h.k {
		heap.Pop(h.top)
	}
	return h.top.IntSlice[0]
}
```
`minHeap` embeds `sort.IntSlice` and adds only `Push` and `Pop`. The k largest numbers stay in the heap, and the weakest of them is the k-th largest.
</details>

### Exercise 3 — k nearest points (medium)

`kClosest(points, k)` returns the `k` points that are nearest to (0, 0), in any order ([LeetCode 973](https://leetcode.com/problems/k-closest-points-to-origin/), Medium). You don't need a square root.

<details><summary>Solution</summary>

```go
func kClosest(points [][]int, k int) [][]int {
	dist := func(p []int) int { return p[0]*p[0] + p[1]*p[1] }
	h := &Heap[[]int]{before: func(a, b []int) bool { return dist(a) > dist(b) }} // farthest on top
	for _, p := range points {
		h.Push(p)
		if len(h.data) > k {
			h.Pop()
		}
	}
	return h.data
}
```
The farthest of the k best points is on top and goes first. If a² + b² is smaller, its square root is smaller too, so whole numbers are enough. The order doesn't matter, and the slice behind the heap is already the answer.
</details>

### Exercise 4 — repair the job queue (medium)

`RunOrder` queues jobs, changes some priorities and returns the order in which the jobs run. It has two bugs, and one of them hides behind the other. Section 9 has everything you need.

<details><summary>Solution</summary>

```go
func (q taskQueue) Swap(i, j int) {
	q[i], q[j] = q[j], q[i]
	q[i].index, q[j].index = i, j
}
// ...
for _, c := range changes {
	tasks[c.Job].priority = c.Priority
	heap.Fix(q, tasks[c.Job].index)
}
```
The first bug is the missing `heap.Fix`. If you add only that, some tests still fail, because `Swap` moved the jobs without updating their indexes, and `Fix` repairs the wrong place.
</details>

### Exercise 5 — pairs with the smallest sums (medium)

Two sorted slices, one number from each: `kSmallestPairs(nums1, nums2, k)` returns the `k` pairs with the smallest sums ([LeetCode 373](https://leetcode.com/problems/find-k-pairs-with-smallest-sums/), Medium). The test has a case with 100,000 numbers in each slice, so you can't build all pairs. Think of section 7: the pairs that start with `nums1[0]` are one sorted list, those with `nums1[1]` are the next.

<details><summary>Solution</summary>

```go
func kSmallestPairs(nums1 []int, nums2 []int, k int) [][]int {
	type pair struct{ i, j int }
	sum := func(p pair) int { return nums1[p.i] + nums2[p.j] }
	h := &Heap[pair]{before: func(a, b pair) bool { return sum(a) < sum(b) }}
	for i := range min(k, len(nums1)) {
		if len(nums2) > 0 {
			h.Push(pair{i, 0}) // the smallest pair of each row
		}
	}
	var out [][]int
	for len(out) < k && len(h.data) > 0 {
		p := h.Pop()
		out = append(out, []int{nums1[p.i], nums2[p.j]})
		if p.j+1 < len(nums2) {
			h.Push(pair{p.i, p.j + 1})
		}
	}
	return out
}
```
A merge of up to `k` sorted rows that are never written down. The heap stores positions, and the function `sum` looks up the values. Rows after the k-th can't contribute, hence `min(k, len(nums1))`. Time O(k log k).
</details>

### Exercise 6 — choose projects (hard)

You have `w` money and time for `k` projects, one after another. Project `i` can start only if you own at least `capital[i]`, and it adds `profits[i]`, which is never negative. `findMaximizedCapital(k, w, profits, capital)` returns the most money you can end up with ([LeetCode 502](https://leetcode.com/problems/ipo/), Hard). Hint: which projects can you afford now, and which of these is the best?

<details><summary>Solution</summary>

```go
func findMaximizedCapital(k int, w int, profits []int, capital []int) int {
	byCapital := make([]int, len(capital)) // project numbers, cheapest first
	for i := range byCapital {
		byCapital[i] = i
	}
	slices.SortFunc(byCapital, func(a, b int) int { return cmp.Compare(capital[a], capital[b]) })
	open := &maxHeap{} // profits of the projects that we can afford
	next := 0
	for range k {
		for next < len(byCapital) && capital[byCapital[next]] <= w {
			heap.Push(open, profits[byCapital[next]])
			next++
		}
		if open.Len() == 0 {
			break
		}
		w += heap.Pop(open).(int)
	}
	return w
}
```
Money only grows, so a project that was affordable once stays affordable. So each project enters the heap once, and the most profitable open one is always the right choice: O(n log n) in total. "Sort by one criterion, keep the open ones in a heap by the other" also solves meeting rooms and task scheduling.
</details>

## Recap

- A heap is a tree in a slice: parent at `(i-1)/2`, children at `2i+1` and `2i+2`, the best item at index 0.
- `container/heap` needs five methods. `Less` is the order, `Push` and `Pop` only change the length and need pointer receivers.
- Call `heap.Push(h, x)` and `heap.Pop(h)`, never the methods. Call `heap.Init` if the slice already has values.
- A generic heap with a `before` function is short, safe at compile time and nearly free of allocations.
- For the k largest, keep the smallest of them on top. For merging, push the first item of each list. For the median, use two heaps.
- Changing an item needs `heap.Fix` and an index that `Swap` keeps up to date, or lazy deletion.
- If you have all items and need them all in order, sort.

## Go deeper

- [Package container/heap](https://pkg.go.dev/container/heap) — read the example `PriorityQueue`, it's the official version of section 9.
- [Heapsort and heaps in the DSA track](../../08-dsa/13_heaps_and_priority_queues.ipynb) — the patterns with pictures, in Python: heap of size k, k-way merge, two heaps, lazy deletion.
- [Source code of container/heap](https://cs.opensource.google/go/go/+/master:src/container/heap/heap.go) — about 100 lines, and after this lesson you can read all of them.
- [Generic heap for x/exp (proposal 77397)](https://github.com/golang/go/issues/77397) — what the Go team itself finds wrong with the old package, and the planned replacement (accepted in December 2026).
- [Open Data Structures: Heaps](https://opendatastructures.org/ods-java/10_Heaps.html) — why building a heap is O(n), with the proof.
- LeetCode, in this order: [Last Stone Weight](https://leetcode.com/problems/last-stone-weight/) (Easy) · [Kth Largest Element in an Array](https://leetcode.com/problems/kth-largest-element-in-an-array/) (Medium) · [Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/) (Medium) · [Task Scheduler](https://leetcode.com/problems/task-scheduler/) (Medium) · [Single-Threaded CPU](https://leetcode.com/problems/single-threaded-cpu/) (Medium) · [Find Median from Data Stream](https://leetcode.com/problems/find-median-from-data-stream/) (Hard) · [Sliding Window Median](https://leetcode.com/problems/sliding-window-median/) (Hard).

**Next:** [lesson 08 — Linked lists and LRU cache](08_linked_lists_and_lru_cache.md).
