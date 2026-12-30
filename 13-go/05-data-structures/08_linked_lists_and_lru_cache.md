# Linked lists and LRU cache — plain pointers, a dummy node, and the one job where lists win

**13 · Go › Data structures · Lesson 08** · ~75 min · Level: Core · Prerequisites: [Structs, methods and pointers](../01-basics/06_structs_methods_and_pointers.md), [Arrays, slices and maps](../01-basics/04_arrays_slices_and_maps.md), [Rust linked lists](../../09-rust/05-data-structures/09_linked_lists_in_rust.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d08...` · benchmarks: `go test -bench . -benchmem ./examples/d08...`
> **Check your exercises:** `go test ./exercises/d08...`, one exercise only: `go test ./exercises/d08... -run TestLRUCache` · solutions in `code/solutions/d08_linked_lists_and_lru_cache/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Work with LeetCode's `*ListNode`: build a list, walk it, insert and delete.
- Remove special cases with a dummy node in front of the list.
- Reverse a list with one line of parallel assignment, and explain why the same line can fail in Python.
- Find the middle and a cycle with a slow and a fast pointer.
- Use `container/list`, and know its price.
- Build a generic LRU cache from a map and a doubly linked list, with O(1) for everything.
- Say with numbers when a linked list beats a slice. (Rarely.)

## Big picture

A linked list is a treasure hunt: every note tells you where the next one is. You can add a stop by changing one note. But to reach stop 500 you have to visit all 499 before it.

If you've read the Rust lesson on this topic, you may expect pain: `Option<Box<ListNode>>`, `take()`, fights with the borrow checker. In Go there's nothing of that. A node is a struct with a pointer, two variables may point to the same node, and the garbage collector removes what nobody points to. All that's left are the algorithms, and a new freedom to make mistakes that no compiler reports.

| Question | Slice | Linked list |
|---|---|---|
| Read item `i` | O(1) | O(i) |
| Add at the end | O(1) on average | O(1) with a tail pointer |
| Insert or delete at a known place | O(n), values move | O(1), pointers change |
| Memory for one `int` | 8 bytes | 16 bytes, and one allocation per node |
| Walking through | fast, values are neighbours | slow, every step may be a cache miss |

In real programs you'll use a slice nearly every time. Linked lists still matter for two reasons: interviewers like them, and a few structures can't do without them. The best-known one is the LRU cache of section 7.

## 1. A node

LeetCode shows you this type in a comment at the top of the editor:

```go
// ListNode is LeetCode's node of a singly linked list.
type ListNode struct {
	Val  int
	Next *ListNode
}
```

The list itself has no type. A `*ListNode` is the first node and, through its `Next`, everything behind it. The empty list is `nil`.

```go
third := &ListNode{Val: 30}
second := &ListNode{20, third}
head := &ListNode{10, second}
fmt.Println(head.Val, head.Next.Val, head.Next.Next.Val, head.Next.Next.Next == nil)
fmt.Println(toSlice(fromSlice(10, 20, 30)), len(toSlice(nil)))
```

```text
10 20 30 true
[10 20 30] 0
```

```mermaid
flowchart LR
    H(["head"]) -.-> A["Val 10<br/>Next"]
    A --> B["Val 20<br/>Next"]
    B --> C["Val 30<br/>Next"]
    C --> N["nil"]
```

**What just happened:** `third` was created without `Next`, so it has the zero value `nil`, and that marks the end of the list. No `Option`, no `Box`. The pointer has to be there, though. A struct that contains itself directly would have infinite size:

```console
invalid recursive type: ListNode refers to itself
```

LeetCode builds and prints the lists for you. On your own machine you need two helpers, because `fmt.Println(head)` shows only the first value and an address:

```go
// fromSlice builds a list from the values.
func fromSlice(values ...int) *ListNode {
	var head *ListNode
	for i := len(values) - 1; i >= 0; i-- {
		head = &ListNode{values[i], head} // from the back: every new node is the new head
	}
	return head
}

// toSlice reads the values of a list.
func toSlice(head *ListNode) []int {
	var out []int
	for n := head; n != nil; n = n.Next {
		out = append(out, n.Val)
	}
	return out
}
```

## 2. Walking and changing

`for n := head; n != nil; n = n.Next` is the loop you'll write most. To insert or delete, you need the node **before** the place, since its `Next` is what changes:

```go
func insertAfter(n *ListNode, val int) {
	n.Next = &ListNode{val, n.Next}
}

func deleteAfter(n *ListNode) {
	if n.Next != nil {
		n.Next = n.Next.Next
	}
}
```

```text
[1 2 3 4]
[1 3 4]
panic: runtime error: invalid memory address or nil pointer dereference
```

**What just happened:** `insertAfter` put the 3 behind the 2. The right side is evaluated first, so the new node takes over the old `Next`. `deleteAfter(head)` jumped over the 2. Nobody frees that node by hand. If nothing else points to it, the garbage collector takes it.

The last line comes from reading `Val` of a nil pointer. It's the typical crash of this lesson. Go has no `Option` that forces you to look first, so make it a habit: **before you write `x.Next.Val`, ask who has checked `x` and `x.Next`.** The checks run from left to right, and `n != nil && n.Next != nil` is safe because `&&` stops at the first `false`.

## 3. The dummy head

Many list problems have an annoying special case: the first node has no node before it. A **dummy node** in front of the list gives it one. Here two sorted lists are merged ([LeetCode 21](https://leetcode.com/problems/merge-two-sorted-lists/), Easy):

```go
func mergeTwoLists(a, b *ListNode) *ListNode {
	var dummy ListNode // stands in front of the first real node
	tail := &dummy
	for a != nil && b != nil {
		if b.Val < a.Val {
			a, b = b, a // now a has the smaller first value
		}
		tail.Next = a
		tail, a = a, a.Next
	}
	tail.Next = a
	if a == nil {
		tail.Next = b
	}
	return dummy.Next
}
```

```text
[1 1 2 4 6 7 9]
[5]
```

**What just happened:** without the dummy, the code would have to ask in every round "is this the first node?". With it, `tail` always points to a real struct, and `tail.Next = a` always works. The result starts behind the dummy. No node was created or copied, only `Next` fields changed.

Swapping `a` and `b` saves a second branch. They're two pointer variables, and you swap them like numbers.

**Use a dummy whenever the head itself may change:** when you merge, delete by value, delete the n-th node, or reverse parts.

## 4. Reversing in one line

```go
func reverseList(head *ListNode) *ListNode {
	var prev *ListNode
	for cur := head; cur != nil; {
		cur.Next, prev, cur = prev, cur, cur.Next
	}
	return prev
}
```

```text
[4 3 2 1] old head: [1]
```

In the middle of the work, after two rounds with the list 1, 2, 3, 4, the picture looks like this:

```mermaid
flowchart LR
    P(["prev"]) -.-> N2["2"]
    N2 --> N1["1"]
    N1 --> E1["nil"]
    C(["cur"]) -.-> N3["3"]
    N3 --> N4["4"]
    N4 --> E2["nil"]
```

**What just happened:** each round turns one arrow around and moves both pointers one step to the right. When `cur` is nil, `prev` is the new head. The old head is now the last node, and that's why printing from it gives only `[1]`.

The line with three assignments deserves a second look. Go works in [two phases](https://go.dev/ref/spec#Assignment_statements): first it evaluates everything on the right **and the pointers on the left**, then it assigns. So `cur.Next` means the old `cur`, wherever it stands in the line. In Python the targets are evaluated one after another, so the order matters. This version fails:

```python
prev, cur, cur.next = cur, cur.next, prev   # cur is already the next node
```

It ends with `AttributeError: 'NoneType' object has no attribute 'next'`. The same order in Go gives the correct result. If you prefer safety over elegance, write four lines: `next := cur.Next`, `cur.Next = prev`, `prev = cur`, `cur = next`. They work in every language.

## 5. Fast and slow

Let one pointer take one step per round and another two. When the fast one arrives at the end, the slow one is in the middle.

```go
func middle(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	return slow
}
```

The same pair finds a cycle. If the list runs in a circle, the fast pointer never reaches the end, and it meets the slow one inside the circle:

```go
func cycleStart(head *ListNode) *ListNode {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
		if slow == fast { // same node, not only the same value
			for slow = head; slow != fast; {
				slow, fast = slow.Next, fast.Next
			}
			return slow
		}
	}
	return nil
}
```

```text
3 4
true
3
```

**What just happened:** the middle of 1 to 5 is 3. With six nodes there are two middle nodes, and this loop returns the second one, 4. If you need the first (to cut the list in two halves), loop while `fast.Next != nil && fast.Next.Next != nil`.

In the second test the 5 pointed back to the 3. `slow == fast` compares addresses, so it asks for the same node and not for the same value. Why does the second loop find the start? Say it takes `a` steps from the head to the start of the circle, and they meet `b` steps later. The slow pointer has made `a+b` steps, the fast one twice as many, so `a+b` is a whole number of rounds. Go `a` more steps from the meeting point, and you've completed whole rounds and stand at the start. A pointer from the head needs exactly `a` steps to get there too.

A map of visited nodes, `map[*ListNode]bool`, also works, since pointers can be keys. It needs O(n) memory.

## 6. `container/list`

The standard library has a doubly linked list. Every element knows both neighbours, so it can be moved or removed in O(1):

```go
l := list.New()
tea := l.PushBack("tea")
l.PushBack("milk")
l.PushFront("bread")
l.MoveToFront(tea) // O(1), because tea knows its neighbours
for e := l.Front(); e != nil; e = e.Next() {
	fmt.Print(e.Value, " ")
}
length := len(l.Front().Value.(string)) // Value is an any
l.Remove(tea)
```

```text
tea bread milk -> tea has 3 letters; 2 items left
```

**What just happened:** `PushBack` returned a `*list.Element`, a handle to the entry. With that handle, `MoveToFront` and `Remove` don't have to search.

The package is older than generics, as `container/heap` is ([lesson 07](07_heaps_and_priority_queues.md)). `Value` has the type `any`, so you need a type assertion to get your string back, and the compiler can't check it.

Don't use this list as a queue or a stack just because it can do that. A slice is shorter and faster (section 8). Its one strength is what we did with `tea`: moving an entry in the middle that you already hold.

## 7. An LRU cache

A cache with room for `max` entries has to throw something away when it's full. **LRU** means: drop the entry that was **least recently used**. Both `Get` and `Put` should cost O(1) ([LeetCode 146](https://leetcode.com/problems/lru-cache/), Medium, a classic in interviews).

Neither structure can do it alone. A map finds an entry at once, but it has no order. A list keeps the order of use, but finding something in it takes O(n). So combine them: **the map points into the list.**

```mermaid
flowchart LR
    subgraph M["map: key to node"]
        KC["c"]
        KA["a"]
    end
    KC --> C["c = 3<br/>newest"]
    KA --> A["a = 1<br/>oldest"]
    C <--> A
```

The version below is generic and brings its own list. `[K comparable, V any]` declares two type parameters: any key type that `==` can compare, any value type.

```go
type LRU[K comparable, V any] struct {
	max   int
	nodes map[K]*node[K, V]
	root  *node[K, V] // no entry: root.next is the newest one, root.prev the oldest
}

type node[K comparable, V any] struct {
	key        K
	value      V
	prev, next *node[K, V]
}

// NewLRU returns an empty cache for max entries.
func NewLRU[K comparable, V any](max int) *LRU[K, V] {
	root := &node[K, V]{}
	root.prev, root.next = root, root // a ring with nobody in it
	return &LRU[K, V]{max: max, nodes: make(map[K]*node[K, V], max), root: root}
}
```

`root` is the dummy head again, this time for both ends. The list is a ring: behind the oldest entry comes `root`, and then the newest. So `prev` and `next` are never nil, and taking out a node needs no `if`:

```go
func (c *LRU[K, V]) unlink(n *node[K, V]) {
	n.prev.next, n.next.prev = n.next, n.prev
}

func (c *LRU[K, V]) linkFirst(n *node[K, V]) {
	n.prev, n.next = c.root, c.root.next
	n.prev.next, n.next.prev = n, n
}
```

With these two, the cache is easy to read:

```go
// Get returns the value of key and marks the entry as used: O(1).
func (c *LRU[K, V]) Get(key K) (V, bool) {
	n, ok := c.nodes[key]
	if !ok {
		var zero V
		return zero, false
	}
	c.unlink(n)
	c.linkFirst(n)
	return n.value, true
}

// Put stores a value and drops the oldest entry if there is no room: O(1).
func (c *LRU[K, V]) Put(key K, value V) {
	if n, ok := c.nodes[key]; ok {
		n.value = value
		c.unlink(n)
		c.linkFirst(n)
		return
	}
	if len(c.nodes) == c.max {
		oldest := c.root.prev
		c.unlink(oldest)
		delete(c.nodes, oldest.key) // that's why a node knows its key
	}
	n := &node[K, V]{key: key, value: value}
	c.nodes[key] = n
	c.linkFirst(n)
}
```

```go
c := NewLRU[string, int](2)
c.Put("a", 1)
c.Put("b", 2)
c.Get("a")    // a is now the newest
c.Put("c", 3) // no room: b was not used for the longest time
```

```text
a 1 true
b 0 false
c 3 true
```

**What just happened:** `Get("a")` moved `a` to the front, so `b` was the oldest when `c` needed room. `Get` returns two values, like a map with "comma ok", and `var zero V` is the way to write "the zero value of a type I don't know".

Three details that interviewers ask about:

- **The node stores its key.** When the oldest node goes, you must delete its map entry too, and from the list you only get the node.
- **`Get` writes.** It changes the order, so two goroutines may not even read at the same time without a lock. A cache that is shared needs a `sync.Mutex`, and an `RWMutex` with a read lock in `Get` would be a bug ([intermediate lesson 05](../02-intermediate/05_sync_and_the_memory_model.md)).
- **The root is a pointer.** LeetCode's `Constructor` returns the cache **by value**. If `root` were a struct inside it, returning would copy it, and the ring would still point to the old copy. A pointer survives the copy.

## 8. What a list costs

The benchmark compares both for 100,000 numbers (best of five runs with `-cpu 1`, 30 December 2026, on the author's machine):

```text sample
BenchmarkSumSlice               27475 ns/op          0 B/op        0 allocs/op
BenchmarkSumList               115499 ns/op          0 B/op        0 allocs/op
BenchmarkSumListScattered     1009893 ns/op          0 B/op        0 allocs/op
BenchmarkBuildSlice            340246 ns/op    4101376 B/op       28 allocs/op
BenchmarkBuildContainerList   6539191 ns/op    5598003 B/op   199745 allocs/op
BenchmarkInsertMiddleSlice      18100 ns/op          0 B/op        0 allocs/op
BenchmarkInsertMiddleList       56941 ns/op         16 B/op        1 allocs/op
```

**What the numbers show:**

- **Adding up:** the list took about four times as long. When the nodes were scattered in memory, as they are in a program that has run for a while, it took roughly 30 times as long (between 27 and 37 times in repeated runs). The processor loads neighbouring values in advance, and in a scattered list there are no neighbours.
- **Building:** `container/list` made two allocations per number, one for the element and one to put the number into an `any`.
- **Inserting in the middle:** this is supposed to be the strength of lists. The slice had to move 50,000 numbers and still won, because the list first had to **walk** to the middle.

A list wins only if you already hold the node. In the LRU cache, the map hands it to you. That's the pattern to look for: *a map or another structure points directly to nodes that often change their place.*

## From Python and Rust

| Task | Python | Rust | Go |
|---|---|---|---|
| node on LeetCode | class with `val`, `next` | `Option<Box<ListNode>>` | `*ListNode` with `Val`, `Next` |
| end of the list | `None` | `None` | `nil` |
| walk | `while n:` | `while let Some(node) = cur` | `for n := head; n != nil; n = n.Next` |
| dummy head | `dummy = ListNode()` | `Box::new(ListNode::new(0))` | `dummy := &ListNode{Next: head}` |
| reverse | order of the targets matters | `take()` every node | one line, any order |
| two pointers into one list | fine | not with two `&mut` | fine |
| same node? | `a is b` | `ptr::eq` | `a == b` |
| cycle | possible, the collector frees it | needs `Rc` and `Weak` | possible, the collector frees it |
| doubly linked list | `deque` (no handles) | `LinkedList` (rarely used) | `container/list` with handles |
| LRU cache | `OrderedDict`, `@lru_cache` | arena with indexes, or a crate | map and list |

**The shift from Python.** Nearly nothing changes. `n.Next.Val` on a missing node panics instead of raising `AttributeError`, and types are fixed. What you lose is `OrderedDict` with `move_to_end`, which solves the LRU problem in ten lines. In Go you build that part yourself.

**The shift from Rust.** This is where Go is much easier, and it's worth knowing why. In Rust, `Box` means "exactly one owner". A singly linked list fits that: each node owns the next one. But slow and fast pointers, a tail pointer or a `prev` field all mean that two places refer to the same node, and one of them wants to change it. That's exactly what the borrow checker forbids. So you count references at run time with `Rc<RefCell<…>>`, or you store nodes in a `Vec` and use indexes as links. Go never asks who owns a node. Any number of pointers may lead to it, and the garbage collector works out when the last one is gone, cycles included.

You pay for it in two ways. The collector has to visit all these small objects, and nothing stops you from changing a list that somebody else is walking through. The index trick from Rust is therefore useful in Go too: nodes in one `[]node` with `int32` links are a single allocation, lie close together, and give the collector nothing to follow if the values contain no pointers.

## Visualize it

All the pointer patterns of this lesson, and the question that leads to each:

```mermaid
flowchart TD
    A["A linked-list problem"] --> B{"may the first node<br/>change?"}
    B -- "yes" --> C["start with a dummy node"]
    B -- "no" --> D{"what do you look for?"}
    C --> D
    D -- "middle or cycle" --> E["slow and fast"]
    D -- "n-th from the end" --> F["two pointers,<br/>n nodes apart"]
    D -- "last nodes first" --> G["reverse the second half"]
    D -- "find and move in O(1)" --> H["map plus<br/>doubly linked list"]
```

**Reading the diagram:** the dummy node isn't an alternative to the others. You combine it with them. Harder problems are chains of these steps: "reorder list" (exercise 4) is middle, reverse, merge.

## Common mistakes

- **Losing the rest of the list.** After `cur.Next = prev` the old `cur.Next` is gone. → Save it first, or assign in parallel.
- **Checking `fast.Next.Next` without checking `fast.Next`.** Works for some lengths, panics for others. → Test every function with 0, 1, 2 and 3 nodes.
- **Forgetting to end the list.** If you move nodes around, the last one may still point to an old neighbour, and you get a cycle. The program then runs forever. → Set `last.Next = nil`.
- **Moving on after a deletion.** After `n.Next = n.Next.Next` the new neighbour hasn't been checked yet. → Stay on `n`. Exercise 1 is about this.
- **Comparing values instead of nodes.** `slow.Val == fast.Val` finds equal numbers, not a cycle. → `slow == fast`.
- **Returning the old head.** After reversing or deleting, `head` may be the last node, or gone. → Return `prev` or `dummy.Next`.
- **Copying a struct that contains the root node of a ring.** The copy points into the original. → Keep a pointer to the root, or return a pointer to the whole struct.
- **Using a list where a slice does the job.** "Many inserts in the middle" isn't a reason as long as you have to search for the place. → Measure first.

## Interview corner

**Q1. When is a linked list better than a slice in Go?**

<details><summary>Answer</summary>

When you hold a pointer to an entry in the middle and want to move or remove it in O(1), as in an LRU cache, or when addresses of entries must stay the same while the collection grows. In nearly all other cases the slice wins, because its values are neighbours in memory and need no allocation of their own.
</details>

**Q2. How does an LRU cache get O(1) for both operations?**

<details><summary>Answer</summary>

A map from the key to a node, and a doubly linked list of the nodes in order of use. `Get` finds the node through the map and moves it to the front. `Put` adds a node at the front and, if the cache is full, removes the last node and its map entry. The list must be doubly linked, since removing a node requires its predecessor. The node must store its key, so that the map entry can be deleted.
</details>

**Q3. Why is a dummy head useful?**

<details><summary>Answer</summary>

It gives the first real node a predecessor. Then inserting, deleting and appending work in the same way everywhere, and an empty result needs no special case either. In the end you return `dummy.Next`. If the variable doesn't leave the function, the compiler can even keep it on the stack.
</details>

**Q4. Explain cycle detection with two pointers. Why must they meet?**

<details><summary>Answer</summary>

The slow pointer moves one step per round, the fast one two. Once both are in the cycle, the distance from fast to slow shrinks by exactly one per round, so it reaches zero and can't jump over it. That takes at most one trip around the cycle: O(n) time, O(1) memory.
</details>

**Q5. In `cur.Next, prev, cur = prev, cur, cur.Next`, does the order matter in Go?**

<details><summary>Answer</summary>

No. The specification says that the operands of pointer indirections on the left and all expressions on the right are evaluated first, and only then the assignments happen. So `cur.Next` on the left refers to the old `cur`. In Python the targets are evaluated from left to right during the assignment, so `cur` must not be assigned before `cur.next`.
</details>

**Q6. Do cycles between nodes leak memory in Go?**

<details><summary>Answer</summary>

No. The garbage collector starts from the roots (global variables and stacks) and marks everything it can reach. A cycle that nobody points to isn't reached and gets freed. Reference counting alone, as with Rust's `Rc`, can't do that. But a node that is still in the cache's map stays alive, so forgetting `delete(c.nodes, key)` is a real leak.
</details>

**Q7. How would you make the LRU cache safe for several goroutines?**

<details><summary>Answer</summary>

Put a `sync.Mutex` into the struct and lock it in `Get` and `Put`. A read lock isn't enough for `Get`, because it changes the list. Under heavy load, split the cache into several parts, each with its own lock, and choose the part by a hash of the key.
</details>

## Exercises

Open `code/exercises/d08_linked_lists_and_lru_cache/exercises.go`. All signatures are LeetCode's. The test file has the helpers `fromSlice` and `toSlice`. If a result contains a cycle, the test says so instead of running forever.

### Exercise 1 — repair the deletion (easy)

`removeElements(head, val)` should remove all nodes with this value ([LeetCode 203](https://leetcode.com/problems/remove-linked-list-elements/), Easy). The code is complete and has two bugs. Find an input for each one before you change anything.

<details><summary>Solution</summary>

```go
func removeElements(head *ListNode, val int) *ListNode {
	dummy := &ListNode{Next: head}
	for n := dummy; n.Next != nil; {
		if n.Next.Val == val {
			n.Next = n.Next.Next // stay here: the new neighbour may have to go too
		} else {
			n = n.Next
		}
	}
	return dummy.Next
}
```
Bug one: the first node was never checked, `[7 1 2]` shows it. The dummy solves this. Bug two: after a deletion the loop went on to the next node and skipped the new neighbour, as in `[1 7 7 2 7]`.
</details>

### Exercise 2 — palindrome (easy)

`isPalindrome(head)` says whether the values read the same from both ends ([LeetCode 234](https://leetcode.com/problems/palindrome-linked-list/), Easy). Copying into a slice is allowed. Then try it with O(1) memory: sections 4 and 5 have both parts.

<details><summary>Solution</summary>

```go
func isPalindrome(head *ListNode) bool {
	slow, fast := head, head
	for fast != nil && fast.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	for back := reverse(slow); back != nil; back, head = back.Next, head.Next {
		if back.Val != head.Val {
			return false
		}
	}
	return true
}
```
`reverse` is the function of section 4. Find the middle, turn the second half around, compare both halves. This changes the caller's list. In a real program you'd turn the half back again, or say so in the comment.
</details>

### Exercise 3 — delete the n-th node from the end (medium)

`removeNthFromEnd(head, n)`, in one pass ([LeetCode 19](https://leetcode.com/problems/remove-nth-node-from-end-of-list/), Medium). What if the first node has to go?

<details><summary>Solution</summary>

```go
func removeNthFromEnd(head *ListNode, n int) *ListNode {
	dummy := &ListNode{Next: head}
	front, back := dummy, dummy
	for range n {
		front = front.Next
	}
	for front.Next != nil {
		front, back = front.Next, back.Next
	}
	back.Next = back.Next.Next
	return dummy.Next
}
```
`front` is always `n` nodes ahead. When it stands on the last node, `back` stands just before the one to delete. In safe Rust two such pointers aren't possible if one of them has to change the list.
</details>

### Exercise 4 — reorder (medium)

`reorderList(head)` changes 1, 2, 3, 4, 5 into 1, 5, 2, 4, 3 by moving the nodes ([LeetCode 143](https://leetcode.com/problems/reorder-list/), Medium). It returns nothing. Why is that enough here?

<details><summary>Solution</summary>

```go
func reorderList(head *ListNode) {
	if head == nil {
		return
	}
	slow, fast := head, head
	for fast.Next != nil && fast.Next.Next != nil {
		slow, fast = slow.Next, fast.Next.Next
	}
	back := reverse(slow.Next)
	slow.Next = nil // cut the list in two
	for front := head; back != nil; {
		front.Next, back.Next, front, back = back, front.Next, front.Next, back.Next
	}
}
```
The first node stays the first, so the caller's pointer remains valid. This time the loop stops at the **first** of two middle nodes, so that the front half is never shorter. Without `slow.Next = nil` the list would end in a cycle.
</details>

### Exercise 5 — LRU cache with `container/list` (medium)

Write `LRUCache` with `Constructor`, `Get` and `Put` ([LeetCode 146](https://leetcode.com/problems/lru-cache/), Medium). Use `container/list` this time, and don't look at section 7. `Get` returns -1 for a missing key.

<details><summary>Solution</summary>

```go
type entry struct{ key, value int }

// LRUCache is a cache that drops the entry that wasn't used for the longest time. (LeetCode 146)
type LRUCache struct {
	capacity int
	order    *list.List // of entry, the newest in front
	places   map[int]*list.Element
}

// Constructor returns an empty cache for capacity entries.
func Constructor(capacity int) LRUCache {
	return LRUCache{capacity, list.New(), map[int]*list.Element{}}
}

// Get returns the value of key, or -1. The entry counts as used.
func (c *LRUCache) Get(key int) int {
	e, ok := c.places[key]
	if !ok {
		return -1
	}
	c.order.MoveToFront(e)
	return e.Value.(entry).value
}

// Put stores a value. The entry counts as used.
func (c *LRUCache) Put(key int, value int) {
	if e, ok := c.places[key]; ok {
		e.Value = entry{key, value}
		c.order.MoveToFront(e)
		return
	}
	if c.order.Len() == c.capacity {
		oldest := c.order.Remove(c.order.Back()).(entry)
		delete(c.places, oldest.key)
	}
	c.places[key] = c.order.PushFront(entry{key, value})
}
```
`Remove` returns the value of the element, so the key for the map is at hand. `order` is a `*list.List`: a `list.List` by value would be copied when `Constructor` returns, with the problem described in section 7.
</details>

### Exercise 6 — reverse in groups (hard)

`reverseKGroup(head, k)` turns every group of `k` nodes around. A rest with fewer nodes stays as it is ([LeetCode 25](https://leetcode.com/problems/reverse-nodes-in-k-group/), Hard). Draw four nodes with `k = 2` and note which arrows change.

<details><summary>Solution</summary>

```go
func reverseKGroup(head *ListNode, k int) *ListNode {
	dummy := &ListNode{Next: head}
	for before := dummy; ; {
		last := before
		for range k {
			if last = last.Next; last == nil {
				return dummy.Next // fewer than k nodes are left
			}
		}
		first, after := before.Next, last.Next
		prev := after // the first node of the group will point behind the group
		for cur := first; cur != after; {
			cur.Next, prev, cur = prev, cur, cur.Next
		}
		before.Next = last
		before = first
	}
}
```
First check that `k` nodes are there, then reverse. Starting `prev` with `after` instead of nil connects the end of the group to the rest at once. After the reversal, `first` is the last node of its group and therefore the predecessor of the next one.
</details>

## Recap

- A list is a `*ListNode`, and the empty list is `nil`. Check for nil before every dereference.
- To insert or delete, stand on the node before the place. A dummy node makes sure there always is one.
- `cur.Next, prev, cur = prev, cur, cur.Next` reverses a list. Go evaluates all operands before it assigns.
- Slow and fast pointers find the middle and cycles. `==` on pointers asks for the same node.
- An LRU cache is a map that points into a doubly linked list. The nodes store their keys, and `Get` changes the order.
- `container/list` stores `any` and allocates for every element. Use it when you need handles.
- For everything else take a slice. It's smaller and several times faster to walk through.

## Go deeper

- [Linked lists in the DSA track](../../08-dsa/08_linked_lists.ipynb) — the same patterns drawn step by step, in Python.
- [Package container/list](https://pkg.go.dev/container/list) — short; compare `insert` and `remove` in its source with section 7.
- [Go specification: assignment statements](https://go.dev/ref/spec#Assignment_statements) — the two phases, with examples.
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — why the same topic fills a whole book in Rust.
- [Open Data Structures: Linked Lists](https://opendatastructures.org/ods-java/3_Linked_Lists.html) — also shows a space-efficient list, a compromise between list and array.
- [Caching in the system-design track](../../10-system-design/01-fundamentals/04_caching.md) — LRU, LFU and expiry times in real systems.
- LeetCode, in this order: [Reverse Linked List](https://leetcode.com/problems/reverse-linked-list/) (Easy) · [Middle of the Linked List](https://leetcode.com/problems/middle-of-the-linked-list/) (Easy) · [Linked List Cycle II](https://leetcode.com/problems/linked-list-cycle-ii/) (Medium) · [Copy List with Random Pointer](https://leetcode.com/problems/copy-list-with-random-pointer/) (Medium) · [Sort List](https://leetcode.com/problems/sort-list/) (Medium) · [Merge k Sorted Lists](https://leetcode.com/problems/merge-k-sorted-lists/) (Hard, with a heap from [lesson 07](07_heaps_and_priority_queues.md)) · [LFU Cache](https://leetcode.com/problems/lfu-cache/) (Hard).

**Next:** [lesson 09 — Trees and tries](09_trees_and_tries.md).
