# Trees and tries — recursion without fear, and a tree in a `for` loop

**13 · Go › Data structures · Lesson 09** · ~75 min · Level: Core · Prerequisites: [Linked lists and LRU cache](08_linked_lists_and_lru_cache.md), [Closures and iterators](../02-intermediate/02_closures_and_iterators.md), [Rust trees](../../09-rust/05-data-structures/10_trees_in_rust.md) · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d09...` · benchmarks: `go test -bench . -benchmem ./examples/d09...`
> **Check your exercises:** `go test ./exercises/d09...`, one exercise only: `go test ./exercises/d09... -run TestTrie` · solutions in `code/solutions/d09_trees_and_tries/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Build and read trees in LeetCode's notation on your own machine.
- Write preorder, inorder and postorder with recursion and a closure, and with a stack of your own.
- Say how deep a recursion may go in Go, and what happens beyond that.
- Search, insert and delete in a binary search tree, check one, and find a lowest common ancestor.
- Turn a tree into an iterator, so that `for v := range inorder(root)` works and `break` stops it.
- Write a trie with an array or a map in every node, and choose between them.

## Big picture

A family tree, the folders on your disk, the tags of a web page: a tree is anything where each item has one parent and any number of children. Two of them matter for this lesson. A **binary search tree** keeps values in order, small ones on the left, large ones on the right. A **trie** (say "try") stores words letter by letter, so that words with the same beginning share a path.

In Go, trees are where the plain pointers from [lesson 08](08_linked_lists_and_lru_cache.md) pay off. There's no `Rc<RefCell<…>>` to unwrap and no recursion limit at 1,000 to work around.

| | Python | Rust on LeetCode | Go |
|---|---|---|---|
| a child | `node.left` or `None` | `Option<Rc<RefCell<TreeNode>>>` | `*TreeNode` or `nil` |
| read a value | `node.val` | `node.borrow().val` | `n.Val` |
| recursion depth | 1,000 by default | limited by a fixed stack | the stack grows, up to 1 GB |
| walk with a loop | generator with `yield from` | iterator struct with a stack | `iter.Seq` |

Almost every tree function has the same shape: **handle nil, ask the left side, ask the right side, combine.** Finding the right question for the two sides is the real work.

## 1. A node, and LeetCode's notation

```go
// TreeNode is LeetCode's node of a binary tree.
type TreeNode struct {
	Val         int
	Left, Right *TreeNode
}
```

LeetCode writes a tree as a list, level by level, with `null` for a missing child: `[3,9,20,null,null,15,7]`. A small function lets you use the same notation in your tests:

```go
// newTree builds a tree from LeetCode's notation: level by level, nil for a missing child.
func newTree(values ...any) *TreeNode {
	if len(values) == 0 || values[0] == nil {
		return nil
	}
	root := &TreeNode{Val: values[0].(int)}
	waiting := []*TreeNode{root} // nodes that still need their children
	for i := 1; i < len(values); i += 2 {
		n := waiting[0]
		waiting = waiting[1:]
		if values[i] != nil {
			n.Left = &TreeNode{Val: values[i].(int)}
			waiting = append(waiting, n.Left)
		}
		if i+1 < len(values) && values[i+1] != nil {
			n.Right = &TreeNode{Val: values[i+1].(int)}
			waiting = append(waiting, n.Right)
		}
	}
	return root
}
```

```go
root := newTree(3, 9, 20, nil, nil, 15, 7)
fmt.Println(root.Val, root.Left.Val, root.Right.Val, root.Left.Left == nil, root.Right.Left.Val)
```

```text
3 9 20 true 15
```

```mermaid
flowchart TD
    A["3"] --> B["9"]
    A --> C["20"]
    C --> D["15"]
    C --> E["7"]
```

**What just happened:** each node waits in a queue until it's its turn to get two children. The parameters have the type `any`, because an `int` can't be nil. The 9 got two nils, so 15 and 7 belong to the 20. The helper is in the test files of this lesson too.

## 2. Recursion

```go
func depth(n *TreeNode) int {
	if n == nil {
		return 0
	}
	return 1 + max(depth(n.Left), depth(n.Right))
}
```

Test for nil **at the start of the function**, not before each call. Then leaves need no special case, and the empty tree works too.

To collect values, use a closure that appends to a variable outside. A closure can call itself only if its variable exists before, hence the two lines `var walk …` and `walk = …`:

```go
func inorderValues(root *TreeNode) []int {
	var out []int
	var walk func(n *TreeNode)
	walk = func(n *TreeNode) {
		if n == nil {
			return
		}
		walk(n.Left)
		out = append(out, n.Val) // before the left walk: preorder; after the right walk: postorder
		walk(n.Right)
	}
	walk(root)
	return out
}
```

```text
depth: 3 inorder: [1 2 3 4 5 6 7]
```

**What just happened:** the tree was `[4, 2, 6, 1, 3, 5, 7]`. Inorder visits the left side, then the node, then the right side, and for a search tree this gives sorted values. The place of the `append` decides the order:

| Order | The node comes … | Typical use |
|---|---|---|
| preorder | before both sides | copy or print a tree, build it again |
| inorder | between them | sorted values of a search tree |
| postorder | after both sides | results that need both children: depth, size, delete |

Because `out` is captured, you don't pass a slice up and down, and the trap with a lost `append` ([basics lesson 04](../01-basics/04_arrays_slices_and_maps.md), section 7) can't happen.

## 3. Your own stack

Interviewers sometimes ask for a version without recursion. Then a slice plays the role of the call stack:

```go
func inorderStack(root *TreeNode) []int {
	var out []int
	var stack []*TreeNode // nodes whose left side is being visited
	for n := root; n != nil || len(stack) > 0; {
		for ; n != nil; n = n.Left {
			stack = append(stack, n)
		}
		n = stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		out = append(out, n.Val)
		n = n.Right
	}
	return out
}
```

```text
preorder: [4 2 1 3 6 5 7]
inorder:  [1 2 3 4 5 6 7]
```

**What just happened:** go left as far as possible and remember every node on the way. Take the last one, write it down, and continue on its right side. Preorder is simpler (see `preorderStack` in the example): take a node, write it down, push right, push left. Left is on top and comes first.

The iterative version has one practical advantage: you can stop in the middle. The k-th smallest value needs only k steps after the way down.

## 4. How deep may a recursion go?

The example builds a chain of a million nodes, each with only a right child, and calls the recursive `depth`:

```text
depth: 1000000
```

**What just happened:** nothing special, and that's the news. In Python this fails at about 1,000 calls unless you raise the limit. In Rust a deep recursion can overflow the fixed stack of the thread. A goroutine starts with a small stack, and the runtime moves it to a larger one when it's full.

There's still a limit, [1 GB on 64-bit systems](https://pkg.go.dev/runtime/debug#SetMaxStack). A recursion that never ends reaches it, and the program stops:

```console
runtime: goroutine stack exceeds 1000000000-byte limit
fatal error: stack overflow
```

You can't catch this one with `recover`. For DSA problems the rule is simple: use recursion and don't worry about the depth.

## 5. Level by level

For questions about levels, take all nodes of a level and collect their children for the next one. This is a breadth-first search ([lesson 10](10_graphs_and_union_find.md) uses it for graphs, [lesson 06](06_stacks_queues_and_deques.md) has the queues):

```go
func levelOrder(root *TreeNode) [][]int {
	var out [][]int
	level := []*TreeNode{root}
	for len(level) > 0 {
		var values []int
		var next []*TreeNode
		for _, n := range level {
			if n != nil {
				values = append(values, n.Val)
				next = append(next, n.Left, n.Right)
			}
		}
		if len(values) > 0 {
			out = append(out, values)
		}
		level = next
	}
	return out
}
```

```text
[[3] [9 20] [15 7]]
```

**What just happened:** `next` receives nils too, and the test inside the loop drops them. After the last level only nils are left, so `values` is empty and nothing is added. You need no counter for "how many nodes belong to this level", because each level has its own slice.

## 6. A binary search tree

The rule: everything on the left is smaller than the node, everything on the right is larger. So a search goes down one path only.

```go
func insert(root *TreeNode, val int) *TreeNode {
	if root == nil {
		return &TreeNode{Val: val}
	}
	if val < root.Val {
		root.Left = insert(root.Left, val)
	} else if val > root.Val {
		root.Right = insert(root.Right, val)
	}
	return root
}
```

`insert` returns the root of the part it was given, and the caller stores it: `root.Left = insert(root.Left, val)`. It's the pattern of `s = append(s, x)`. A function can't change the caller's pointer, so it returns the new one. Deleting works the same way:

```go
func remove(root *TreeNode, val int) *TreeNode {
	switch {
	case root == nil:
		return nil
	case val < root.Val:
		root.Left = remove(root.Left, val)
	case val > root.Val:
		root.Right = remove(root.Right, val)
	case root.Left == nil:
		return root.Right
	case root.Right == nil:
		return root.Left
	default: // two children: the next larger value takes this place
		next := root.Right
		for next.Left != nil {
			next = next.Left
		}
		root.Val = next.Val
		root.Right = remove(root.Right, next.Val)
	}
	return root
}
```

```text
[[50] [30 70] [20 40 60 80]] true false
[[60] [30 70] [20 40 80]] [20 30 40 60 70 80]
depth with 1000 values: sorted order 1000 random order 23
```

**What just happened:** the 50 had two children. Its place was taken by the 60, the smallest value on its right side, and the 60 was removed further down. A node with one child or none is simply replaced by that child, or by nil.

The last line shows the weakness. All operations cost O(depth). With values in random order the depth stays small, 23 levels for 1,000 values. With **sorted** input every value goes to the right, and the tree is a linked list. Libraries use trees that rebalance themselves (red-black trees, B-trees). Go's standard library has none. [Lesson 03](03_binary_search_and_sorted_data.md) compares the options, and on LeetCode you can import `github.com/emirpasic/gods`.

## 7. Is it a search tree?

A popular wrong answer compares every node with its two children. The tree `[5, 3, 8, 2, 6]` passes that test, although the 6 is on the left side of the 5. Each node has to respect **all** its ancestors, so hand down the limits:

```go
func between(n *TreeNode, low, high int) bool {
	if n == nil {
		return true
	}
	return low < n.Val && n.Val < high && between(n.Left, low, n.Val) && between(n.Right, n.Val, high)
}
```

```text
true false
```

**What just happened:** on the way left, the node's value becomes the upper limit, on the way right the lower one. The first call uses `math.MinInt` and `math.MaxInt`. LeetCode's values are in the 32-bit range and Go's `int` has 64 bits there, so no node can be equal to these limits. In Rust, where the values are `i32`, you need `Option` or `i64` for this.

## 8. Lowest common ancestor

Which node is the deepest one that has both `p` and `q` below it? (A node also counts as its own ancestor.)

```go
func lowestCommonAncestor(root, p, q *TreeNode) *TreeNode {
	if root == nil || root == p || root == q {
		return root
	}
	left := lowestCommonAncestor(root.Left, p, q)
	right := lowestCommonAncestor(root.Right, p, q)
	if left != nil && right != nil {
		return root // one on each side: here the two ways meet
	}
	return cmp.Or(left, right) // the one that isn't nil
}
```

```text
5 3 5
```

**What just happened:** the function returns whatever it finds of the two. If both sides report something, the current node is the meeting point. If only one side does, its answer is passed up. `cmp.Or` returns the first argument that isn't the zero value, and it works for pointers as well (Go 1.22). The comparison `root == p` asks for the same node, not for an equal value.

## 9. A tree in a `for` loop

With an iterator the caller decides what happens with the values, and when it's enough. The type is `iter.Seq[int]` (Go 1.23), a function that calls `yield` for every value ([intermediate lesson 02](../02-intermediate/02_closures_and_iterators.md) explains it):

```go
// inorder gives the values of a search tree in sorted order, one at a time.
func inorder(root *TreeNode) iter.Seq[int] {
	return func(yield func(int) bool) {
		push(root, yield)
	}
}

// push hands all values under n to yield. It returns false if the loop wants no more.
func push(n *TreeNode, yield func(int) bool) bool {
	return n == nil || push(n.Left, yield) && yield(n.Val) && push(n.Right, yield)
}
```

```go
for v := range inorder(root) {
	if v > 55 {
		break
	}
	fmt.Print(v, " ")
}
fmt.Println()
fmt.Println(slices.Collect(inorder(root)))
```

```text
20 30 40 50 
[20 30 40 50 60 70 80]
```

**What just happened:** `push` is one line, and it says everything: an empty tree is done; otherwise first the left side, then the node, then the right side, and stop at the first `false`. `&&` binds more tightly than `||`, so no parentheses are needed.

The **return value** is the part that people forget. When the loop breaks, `yield` returns `false`, and every level of the recursion has to pass that on. If one level ignores it and calls `yield` again, the program panics:

```console
panic: runtime error: range function continued iteration after function for loop body returned false
```

Compared with collecting everything in a slice, the iterator needs no memory for the result and does only the necessary work.

## 10. Tries

A trie node has no letter of its own. The letters are on the ways between the nodes, and a flag says "a word ends here":

```mermaid
flowchart LR
    R(("root")) -- "c" --> C(("&nbsp;"))
    C -- "a" --> CA(("&nbsp;"))
    CA -- "r" --> CAR(("word"))
    CAR -- "d" --> CARD(("word"))
    CAR -- "e" --> CARE(("word"))
    CA -- "t" --> CAT(("word"))
    R -- "d" --> D(("&nbsp;"))
    D -- "o" --> DO(("&nbsp;"))
    DO -- "g" --> DOG(("word"))
```

If the words consist of the letters a to z, an array of 26 pointers is the simplest choice:

```go
// Trie stores words of the letters a to z.
type Trie struct {
	children [26]*Trie
	word     bool // a word ends here
}

// Insert adds a word.
func (t *Trie) Insert(word string) {
	for i := range len(word) {
		c := word[i] - 'a'
		if t.children[c] == nil {
			t.children[c] = &Trie{}
		}
		t = t.children[c]
	}
	t.word = true
}

// find returns the node at the end of prefix, or nil.
func (t *Trie) find(prefix string) *Trie {
	for i := 0; i < len(prefix) && t != nil; i++ {
		t = t.children[prefix[i]-'a']
	}
	return t
}
```

```text
true false true
[car card care] []
true
one node: 216 bytes with an array, 16 bytes plus the map
```

**What just happened:** `t = t.children[c]` moves the receiver down the tree. That's allowed, because `t` is a local variable, a copy of the caller's pointer. "car" is a word. "ca" exists as a node but isn't a word, and for "cow" there's no way. `Words("car")` collects everything below a node, in alphabetical order, because the array is in that order.

The third `true` belongs to a second version with `map[rune]*MapTrie`, which accepts any character, here the word "tür". It must create its map before the first write. The array doesn't have this problem, since its zero value is 26 nils.

Which one is better? The benchmark stores 10,000 random words of 3 to 10 letters and looks them all up (best of five runs with `-cpu 1`, 30 December 2026, on the author's machine):

```text sample
BenchmarkBuildTrieArray    3556103 ns/op    9652832 B/op     43093 allocs/op
BenchmarkBuildTrieMap      6676891 ns/op    7402720 B/op    112361 allocs/op
BenchmarkBuildSet           568238 ns/op     873272 B/op        79 allocs/op
BenchmarkFindTrieArray      186510 ns/op          0 B/op         0 allocs/op
BenchmarkFindSet             85440 ns/op          0 B/op         0 allocs/op
```

**What the numbers show:** the map version saved less than a quarter of the memory and took nearly twice as long to build. More important is the third line. A plain `map[string]bool` was six times as fast to build as the array trie, needed a tenth of the memory, and was faster to search. **So a trie isn't a better set.** Use it for the questions that a set can't answer: which words start with this prefix? Does any word go on like this?

## From Python and Rust

| Task | Python | Rust (LeetCode's types) | Go |
|---|---|---|---|
| empty tree | `if not node:` | `if let Some(n) = node` | `if n == nil` |
| depth | `1 + max(depth(l), depth(r))` | the same with `borrow()` | `1 + max(depth(n.Left), depth(n.Right))` |
| inner recursive function | `def walk(n): …` | a separate `fn` | `var walk func(…)`, then assign |
| change a captured variable | `nonlocal best` | pass `&mut best` | just assign to it |
| change a child | `n.left = insert(n.left, v)` | `borrow_mut()`, `take()` | `n.Left = insert(n.Left, v)` |
| lazy traversal | `yield from walk(n.left)` | struct with a stack and `next()` | `iter.Seq`, pass on `false` |
| no value yet | `float("-inf")` | `Option` or `i64::MIN` | `math.MinInt` |
| trie node | `dict` of dicts, `defaultdict` | `[Option<Box<Trie>>; 26]` | `[26]*Trie` |
| sorted map | `sortedcontainers` | `BTreeMap` | none in the standard library |

**The shift from Python.** The code looks alike. Three things get easier: no recursion limit, no `nonlocal`, and an iterator that doesn't pass every value through all levels of the tree as nested `yield from` generators do. One thing gets harder: Go has no `yield` statement that pauses your function. You receive `yield` as a function, call it, and must obey its answer.

**The shift from Rust.** On LeetCode, half of a Rust tree solution is about `Rc`, `clone` and `borrow`. In Go this layer disappears, and with it the panic `already borrowed`. What disappears too is the guarantee that a node has a well-defined owner: a function that receives `root` can change your tree, and you'll see it only in its comment, or in the results. The other loss is `BTreeMap`. For sorted data that changes all the time, Go programmers often keep a sorted slice or import a package.

## Visualize it

How to choose the way through a tree:

```mermaid
flowchart TD
    A["What does a node need to know?"] --> B{"where does the<br/>information come from?"}
    B -- "from its children" --> C["postorder: ask both sides,<br/>combine, return"]
    B -- "from its ancestors" --> D["preorder: pass it down<br/>as a parameter"]
    B -- "from the value before it<br/>in sorted order" --> E["inorder, on a search tree"]
    B -- "from its level" --> F["level by level<br/>with two slices"]
    C --> G["depth, diameter,<br/>common ancestor"]
    D --> H["valid search tree,<br/>path sum"]
    E --> I["k-th smallest,<br/>sorted output"]
    F --> J["right side view,<br/>average per level"]
```

**Reading the diagram:** before you write code, answer the question at the top. "What do I return, and what do I pass down?" is the design of nearly every tree function. The diameter in exercise 1 is the case in which the returned value (the depth) isn't the answer. The answer is collected on the side, in a captured variable.

## Common mistakes

- **Checking `n.Left != nil` before every call.** It works, but doubles the code and forgets the empty tree. → One check for nil at the start.
- **`walk := func(…) { walk(…) }`.** Inside the function the name doesn't exist yet: `undefined: walk`. → `var walk func(n *TreeNode)` first.
- **Calling `insert(root, v)` and ignoring the result.** With an empty tree nothing happens. → `root = insert(root, v)`.
- **Checking a search tree with the direct children only.** → Pass limits down, or check that the inorder values rise.
- **Ignoring the result of `yield`.** Works until somebody writes `break`. → Return a `bool` from the helper and pass it on.
- **Storing `path` in the result.** In "all paths" problems later steps overwrite the shared array. → Append `slices.Clone(path)`, or convert to a string.
- **`word[i]-'a'` with a capital letter or an umlaut.** The index is out of range and the program panics. → Check the constraints, or use the map version.
- **Expecting O(log n) from a plain search tree.** Sorted input makes it O(n). → Shuffle the input, or use a balanced tree.

## Interview corner

**Q1. What are the three depth-first orders, and when do you use each?**

<details><summary>Answer</summary>

Preorder visits the node before its sides (copying, serializing), inorder between them (sorted order in a search tree), postorder after them (anything calculated from the children, such as depth or size). All three visit every node once, O(n) time, and need O(depth) memory for the stack.
</details>

**Q2. Can recursion overflow the stack in Go?**

<details><summary>Answer</summary>

Yes, but late. Goroutine stacks start at a few kilobytes and grow by being copied to a larger place. The limit is 1 GB on 64-bit systems. Beyond it the program ends with `fatal error: stack overflow`, and `recover` doesn't help. A depth of a million is no problem in this lesson's example. For input from strangers, for example nested JSON, set a limit of your own.
</details>

**Q3. How do you check whether a tree is a binary search tree?**

<details><summary>Answer</summary>

Pass a lower and an upper limit down: left children get the node's value as the upper limit, right children as the lower one. Or walk inorder and check that each value is larger than the one before. Both take O(n). Comparing each node only with its children is wrong, because a deeper node can break the rule of a more distant ancestor.
</details>

**Q4. Delete a node with two children from a search tree. What takes its place?**

<details><summary>Answer</summary>

The next larger value, which is the leftmost node of the right side (or, equally good, the next smaller one). Copy its value into the node, then delete it further down. That deletion is easy, since the leftmost node has no left child. The cost is O(depth).
</details>

**Q5. Trie or hash set?**

<details><summary>Answer</summary>

For "is this word in the list?" the set is faster and much smaller. The trie wins when prefixes matter: autocomplete, the longest matching prefix, words with wildcards, or a search on a letter grid that should stop as soon as no word can follow. A sorted slice with binary search is a third option for prefixes if the words don't change.
</details>

**Q6. What must a recursive iterator with `iter.Seq` do that a Python generator doesn't have to?**

<details><summary>Answer</summary>

It must look at the result of `yield`. `false` means that the loop has ended, by `break`, `return` or a jump to an outer loop, and then no level of the recursion may call `yield` again. So the helper returns a `bool`, and each call is joined with `&&`. In Python the generator is paused and can simply be thrown away.
</details>

**Q7. Would you put the children of a trie node into an array or a map?**

<details><summary>Answer</summary>

Array for a small, fixed alphabet: simple, fast, no allocation except the node, and the children are in order. But each node costs 26 pointers, 208 bytes, even if it has one child. A map for large alphabets such as Unicode. For big dictionaries both are wasteful, and one uses compressed tries that store whole pieces of words in a node.
</details>

## Exercises

Open `code/exercises/d09_trees_and_tries/exercises.go`. The test file contains `newTree`, so you can add your own cases in LeetCode's notation.

### Exercise 1 — diameter (easy)

`diameterOfBinaryTree(root)` returns the number of edges on the longest way between any two nodes. The way doesn't have to pass through the root ([LeetCode 543](https://leetcode.com/problems/diameter-of-binary-tree/), Easy).

<details><summary>Solution</summary>

```go
func diameterOfBinaryTree(root *TreeNode) int {
	best := 0
	var depth func(n *TreeNode) int
	depth = func(n *TreeNode) int {
		if n == nil {
			return 0
		}
		left, right := depth(n.Left), depth(n.Right)
		best = max(best, left+right) // the longest way that turns around in n
		return 1 + max(left, right)
	}
	depth(root)
	return best
}
```
The function returns the depth, and the closure keeps the best answer on the side. Calling a separate `depth` for each node would give the same result in O(n²) for a chain.
</details>

### Exercise 2 — repair the check (medium)

`isValidBST(root)` contains the popular mistake of section 7 ([LeetCode 98](https://leetcode.com/problems/validate-binary-search-tree/), Medium). First find a tree with a wrong result. Then solve it, but not with limits this time: use the fact that inorder gives rising values.

<details><summary>Solution</summary>

```go
func isValidBST(root *TreeNode) bool {
	last := math.MinInt // the value before this one, in sorted order
	var rising func(n *TreeNode) bool
	rising = func(n *TreeNode) bool {
		if n == nil {
			return true
		}
		if !rising(n.Left) || n.Val <= last {
			return false
		}
		last = n.Val
		return rising(n.Right)
	}
	return rising(root)
}
```
`[5 2 7 1 6]` fools the original: 6 is larger than its parent 2, but it's on the left side of 5. Inorder gives 1, 2, 6, 5, and the 5 is smaller than the value before it.
</details>

### Exercise 3 — k-th smallest (medium)

`kthSmallest(root, k)` in a search tree ([LeetCode 230](https://leetcode.com/problems/kth-smallest-element-in-a-bst/), Medium). Stop as soon as you have it.

<details><summary>Solution</summary>

```go
func kthSmallest(root *TreeNode, k int) int {
	var stack []*TreeNode
	for n := root; n != nil || len(stack) > 0; {
		for ; n != nil; n = n.Left {
			stack = append(stack, n)
		}
		n = stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if k--; k == 0 {
			return n.Val
		}
		n = n.Right
	}
	return -1 // fewer than k values
}
```
Section 3 with a counter: O(depth + k). With the iterator of section 9 it's even shorter: `for v := range inorder(root) { if k--; k == 0 { return v } }`.
</details>

### Exercise 4 — the leaves as an iterator (medium)

Write `leaves(root)`, an `iter.Seq[int]` with the values of all leaves from left to right. Then `leafSimilar(root1, root2)` is one line ([LeetCode 872](https://leetcode.com/problems/leaf-similar-trees/), Easy). The test also breaks out of the loop.

<details><summary>Solution</summary>

```go
func leaves(root *TreeNode) iter.Seq[int] {
	return func(yield func(int) bool) {
		pushLeaves(root, yield)
	}
}

// pushLeaves returns false if the loop wants no more values.
func pushLeaves(n *TreeNode, yield func(int) bool) bool {
	if n == nil {
		return true
	}
	if n.Left == nil && n.Right == nil {
		return yield(n.Val)
	}
	return pushLeaves(n.Left, yield) && pushLeaves(n.Right, yield)
}

// leafSimilar says whether two trees have the same leaves in the same order. (LeetCode 872)
func leafSimilar(root1 *TreeNode, root2 *TreeNode) bool {
	return slices.Equal(slices.Collect(leaves(root1)), slices.Collect(leaves(root2)))
}
```
`Collect` reads both trees completely. To stop at the first difference you'd have to walk through both at the same time, with `iter.Pull`.
</details>

### Exercise 5 — a trie (medium)

`Trie` with `Constructor`, `Insert`, `Search` and `StartsWith` ([LeetCode 208](https://leetcode.com/problems/implement-trie-prefix-tree/), Medium). Write it without looking at section 10. What do `Search` and `StartsWith` have in common?

<details><summary>Solution</summary>

```go
func (t *Trie) find(prefix string) *Trie {
	for i := 0; i < len(prefix) && t != nil; i++ {
		t = t.children[prefix[i]-'a']
	}
	return t
}

// Search says whether the word was inserted.
func (t *Trie) Search(word string) bool {
	n := t.find(word)
	return n != nil && n.word
}

// StartsWith says whether an inserted word starts with prefix.
func (t *Trie) StartsWith(prefix string) bool {
	return t.find(prefix) != nil
}
```
Both walk down the same way, and `Search` also looks at the flag. The type and `Insert` are those of section 10.
</details>

### Exercise 6 — words on a board (hard)

`findWords(board, words)` returns the words that you can read by moving from cell to cell, up, down, left or right, without using a cell twice ([LeetCode 212](https://leetcode.com/problems/word-search-ii/), Hard). Searching the board once per word is too slow. Put the words into a trie and let it tell you when to turn back.

<details><summary>Solution</summary>

```go
func findWords(board [][]byte, words []string) []string {
	root := &Trie{}
	for _, w := range words {
		root.Insert(w)
	}
	var out []string
	var walk func(row, col int, n *Trie, path []byte)
	walk = func(row, col int, n *Trie, path []byte) {
		if row < 0 || row == len(board) || col < 0 || col == len(board[0]) || board[row][col] == '#' {
			return
		}
		letter := board[row][col]
		if n = n.children[letter-'a']; n == nil {
			return // no word goes on like this
		}
		path = append(path, letter)
		if n.word {
			out = append(out, string(path))
			n.word = false // report every word once
		}
		board[row][col] = '#' // this cell is in use
		walk(row-1, col, n, path)
		walk(row+1, col, n, path)
		walk(row, col-1, n, path)
		walk(row, col+1, n, path)
		board[row][col] = letter
	}
	for row := range board {
		for col := range board[row] {
			walk(row, col, root, nil)
		}
	}
	return out
}
```
The walk over the board and the walk down the trie happen together. `string(path)` makes a copy, so it's safe that all steps share the array behind `path`. The `#` marks used cells and is taken back at the end, the usual pattern of backtracking.
</details>

## Recap

- A tree is a `*TreeNode`, and the empty tree is nil. Check for nil once, at the start of the function.
- Recursive closures need `var walk func(…)` first. They can change captured variables, so results are easy to collect.
- Go's stacks grow, and a depth of a million is fine. The limit is 1 GB, and going beyond it can't be caught.
- `insert` and `remove` return the root of their part. Store it, as with `append`.
- A plain search tree is only as good as its depth. The standard library has no balanced tree.
- An iterator over a tree calls `yield` and passes `false` up through all levels.
- A trie answers questions about prefixes. For plain membership a map is smaller and faster.

## Go deeper

- [Trees and traversals](../../08-dsa/11_trees_and_traversals.ipynb), [Binary search trees](../../08-dsa/12_binary_search_trees.ipynb) and [Tries](../../08-dsa/17_tries.ipynb) in the DSA track — all patterns with pictures, in Python.
- [Range Over Function Types](https://go.dev/blog/range-functions) — the Go blog uses a binary tree as one of its examples.
- [Package iter](https://pkg.go.dev/iter) — naming conventions for iterators, and `Pull`.
- [Open Data Structures: Binary Trees](https://opendatastructures.org/ods-java/6_Binary_Trees.html) — how balanced trees keep their depth small (chapters 6 to 9).
- [Package gods](https://pkg.go.dev/github.com/emirpasic/gods) — red-black trees, AVL trees and B-trees for Go, also available on LeetCode.
- LeetCode, in this order: [Invert Binary Tree](https://leetcode.com/problems/invert-binary-tree/) (Easy) · [Balanced Binary Tree](https://leetcode.com/problems/balanced-binary-tree/) (Easy) · [Binary Tree Right Side View](https://leetcode.com/problems/binary-tree-right-side-view/) (Medium) · [Delete Node in a BST](https://leetcode.com/problems/delete-node-in-a-bst/) (Medium) · [Lowest Common Ancestor of a Binary Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/) (Medium) · [Design Add and Search Words Data Structure](https://leetcode.com/problems/design-add-and-search-words-data-structure/) (Medium) · [Binary Tree Maximum Path Sum](https://leetcode.com/problems/binary-tree-maximum-path-sum/) (Hard) · [Serialize and Deserialize Binary Tree](https://leetcode.com/problems/serialize-and-deserialize-binary-tree/) (Hard).

**Next:** [lesson 10 — Graphs and union-find](10_graphs_and_union_find.md).
