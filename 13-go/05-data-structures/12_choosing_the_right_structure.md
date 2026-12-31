# Choosing the right structure — from the problem to the tool, and one sheet for three languages

**13 · Go › Data structures · Lesson 12** · ~90 min · Level: Core · Prerequisites: lessons [01](01_complexity_and_dsa_in_go.md) to [10](10_graphs_and_union_find.md) of this section; [11](11_advanced_structures.md) helps · updated: 2026-12-31

> **Run the example** (from `13-go/code`): `go run ./examples/d12...`
> **Check your exercises:** `go test ./exercises/d12...`, one exercise only: `go test ./exercises/d12... -run TestTwitter` · solutions in `code/solutions/d12_choosing_the_right_structure/`
> **Go version used for all output and error messages:** go1.27.5, December 2026.

## What you'll learn

- Choose a structure by writing down the operations and reading the limits of a problem.
- Recognise the usual signals in a problem statement.
- Write eight short templates from memory.
- Combine two structures when one isn't enough.
- Translate between Python, Rust and Go with one complete sheet.
- Avoid the Go traps that cost the most time in DSA code, and practise all of it against the clock.

## Big picture

Think of a carpenter with a full toolbox. Knowing each tool is the smaller part of the work. The larger part is to look at a piece of wood and know which one to take. The lessons so far showed the tools. This one is about the look at the wood.

Go makes the choice easier than other languages in one way: there are so few tools. Slices and maps cover most problems. A heap, a tree or union-find comes in for a few clear signals. What Go doesn't have (a sorted map, a set type, a deque), you replace with a short pattern, and you should know those patterns without looking them up.

| Step | Question | Example: "the k most frequent words" |
|---|---|---|
| 1. operations | What must happen, and how often? | count each word once, then find the best k once |
| 2. limits | How large is n? What may it cost? | 10⁵ words: O(n log n) is fine |
| 3. structure | What makes the frequent operation cheap? | map for counting, sorting or a heap for the best k |
| 4. traps | What does Go do differently here? | map order is random, so break ties explicitly |

## 1. Read the limits first

The size of the input tells you which running time is expected, often before you have an idea. The rule of thumb: about 10⁸ simple steps per second.

| Largest n | Fast enough | Typical tools |
|---|---|---|
| 10 or 11 | O(n!) | all permutations |
| about 20 | O(2ⁿ) | subsets, bit masks |
| about 400 | O(n³) | three loops, Floyd-Warshall |
| about 5,000 | O(n²) | two loops, a DP table |
| 10⁵ to 10⁶ | O(n log n) | sorting, heap, binary search per item |
| 10⁷ and more | O(n), O(log n) | one pass, two pointers, binary search on the answer |

It also works the other way round. If n is 20, nobody expects a clever O(n log n) solution, and you should think of trying everything.

## 2. Signals in the problem

| When you read … | think of … | Lesson |
|---|---|---|
| "seen before", "duplicate", "pair with sum k" | map or set | [05](05_maps_and_sets.md) |
| "anagram", "same letters" | `[26]int`, also as a map key | [04](04_strings_and_bytes_for_dsa.md) |
| "part of an array with sum k" | prefix sums and a map | [05](05_maps_and_sets.md) |
| "longest/shortest part such that …" | sliding window | [02](02_slices_and_sorting_for_dsa.md) |
| "sorted", "pair in a sorted array" | binary search, two pointers | [03](03_binary_search_and_sorted_data.md) |
| "smallest x such that it's possible" | binary search on the answer | [03](03_binary_search_and_sorted_data.md) |
| "matching brackets", "undo" | stack | [06](06_stacks_queues_and_deques.md) |
| "next larger", "how long until" | monotonic stack | [06](06_stacks_queues_and_deques.md) |
| "k largest", "k closest", "always the next best" | heap | [07](07_heaps_and_priority_queues.md) |
| "least recently used", "move in O(1)" | map and doubly linked list | [08](08_linked_lists_and_lru_cache.md) |
| "starts with", "autocomplete" | trie, or sorted slice and binary search | [09](09_trees_and_tries.md) |
| "fewest steps", "spreads every minute" | breadth-first search | [10](10_graphs_and_union_find.md) |
| "connected", "merge groups" | union-find or depth-first search | [10](10_graphs_and_union_find.md) |
| "must come before" | topological order | [10](10_graphs_and_union_find.md) |
| "all ways", "all combinations" | backtracking | section 3 |
| "number of ways", "minimum cost", with choices | dynamic programming | [11](11_advanced_structures.md) |
| "sum of a range", asked many times | prefix sums, Fenwick tree | [11](11_advanced_structures.md) |

Signals are hints, not proofs. "Longest part such that …" isn't a sliding window if the numbers may be negative, because then a longer window can have a smaller sum. Check the condition before you start typing.

## 3. Eight templates

Practise these until you can write each one in two or three minutes without looking. The example runs all of them:

```text
window:          4
first true:      8
monotonic stack: [5 5 -1 4 -1]
prefix and map:  5
heap:            [1 2 4]
breadth first:   [0 1 1 2 3 -1]
backtracking:    [[1 2] [1 3] [1 4] [2 3] [2 4] [3 4]]
union-find:      3
```

**Sliding window.** Let in, shrink, note:

```go
best, sum, left := 0, 0, 0
for right, v := range nums {
	sum += v // 1. let the new value in
	for sum > limit {
		sum -= nums[left] // 2. shrink until the window is valid again
		left++
	}
	best = max(best, right-left+1) // 3. note the result
}
return best
```

**Binary search on the answer.** All you need is a condition that is first false and then true forever:

```go
return sort.Search(n, func(x int) bool { return x*x >= n }) // false, false, ..., true, true
```

**Monotonic stack.** The stack holds the indexes that are still waiting:

```go
for i, v := range nums {
	for len(waiting) > 0 && nums[waiting[len(waiting)-1]] < v {
		out[waiting[len(waiting)-1]] = v
		waiting = waiting[:len(waiting)-1]
	}
	waiting = append(waiting, i)
}
```

**Prefix sums and a map.** Look up first, then store:

```go
seen := map[int]int{0: 1} // how often each sum from the start has occurred
sum, count := 0, 0
for _, v := range nums {
	sum += v
	count += seen[sum-k]
	seen[sum]++
}
return count
```

**Heap.** The shortest version for numbers. For a max-heap, add your own `Less`:

```go
type minHeap struct{ sort.IntSlice }

func (h *minHeap) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }
func (h *minHeap) Pop() any {
	last := h.IntSlice[len(h.IntSlice)-1]
	h.IntSlice = h.IntSlice[:len(h.IntSlice)-1]
	return last
}
```

**Breadth first.** The distance slice also remembers what you've seen:

```go
dist := slices.Repeat([]int{-1}, len(graph))
dist[start] = 0
for queue := []int{start}; len(queue) > 0; queue = queue[1:] {
	for _, next := range graph[queue[0]] {
		if dist[next] == -1 {
			dist[next] = dist[queue[0]] + 1
			queue = append(queue, next)
		}
	}
}
return dist
```

**Backtracking.** Choose, go on, take it back, and clone what you store:

```go
try = func(first int) {
	if len(path) == k {
		out = append(out, slices.Clone(path)) // path keeps changing
		return
	}
	for i := first; i <= n; i++ {
		path = append(path, i)    // choose
		try(i + 1)                // go on
		path = path[:len(path)-1] // take it back
	}
}
```

**Union-find.** A slice and a closure are enough for one function:

```go
find := func(x int) int {
	for parent[x] != x {
		parent[x] = parent[parent[x]]
		x = parent[x]
	}
	return x
}
```

**What just happened:** each template has one line that people get wrong. In the window it's the `for` that shrinks (an `if` isn't enough). In the prefix sums it's the start value `{0: 1}`. In the breadth-first search it's marking the node when it's appended. In backtracking it's the `Clone`. Learn these four lines first.

## 4. Two structures together

Often no single structure makes all operations cheap. Then keep the same data twice, each copy arranged for one question, and change both in the same method:

| Need | Combination | Example |
|---|---|---|
| find by key, and the order of use | map and linked list | LRU cache, [lesson 08](08_linked_lists_and_lru_cache.md) |
| find by key, and random choice | map and slice | [Insert Delete GetRandom O(1)](https://leetcode.com/problems/insert-delete-getrandom-o1/) |
| find by key, and the best one | map and heap with `Fix`, or lazy deletion | [lesson 07](07_heaps_and_priority_queues.md) |
| latest value before a time, per key | map of sorted slices | [Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/) |
| find by key, and rank | map and sorted slice | the leaderboard below |

```go
// Leaderboard finds a player by name and by rank.
type Leaderboard struct {
	points  map[string]int // name to points
	ranking []entry        // the same data, best first
}
```

```go
// Add gives points to a player: O(n), because the slice has to move.
func (l *Leaderboard) Add(name string, points int) {
	old, known := l.points[name]
	if known {
		i, _ := slices.BinarySearchFunc(l.ranking, entry{name, old}, better)
		l.ranking = slices.Delete(l.ranking, i, i+1)
	}
	e := entry{name, old + points}
	l.points[name] = e.points
	i, _ := slices.BinarySearchFunc(l.ranking, e, better)
	l.ranking = slices.Insert(l.ranking, i, e)
}
```

```text
[{Ada 80} {Bob 70}] 3
```

**What just happened:** Ada first had 50 points and then got 30 more. The map told us her old points, and only with them could the binary search find her entry in the ranking. If you forget to delete the old entry, she appears twice. `better` compares points first and names second, so no two entries are equal and the search always hits the right one.

Inserting moves the slice, so `Add` is O(n). For a few thousand players that's fast enough. With a million, you'd take a tree from a package, since Go has [no sorted map](03_binary_search_and_sorted_data.md#5-theres-no-sorted-map) of its own.

## From Python and Rust

The complete sheet for DSA. `a` is a slice, `m` a map, `s` a string. The last column names the lesson of this section.

**Slices and sorting**

| Task | Python | Rust | Go | Cost | |
|---|---|---|---|---|---|
| n zeros | `[0] * n` | `vec![0; n]` | `make([]int, n)` | O(n) | 02 |
| push | `a.append(x)` | `a.push(x)` | `a = append(a, x)` | O(1)* | 02 |
| pop | `x = a.pop()` | `a.pop()`, an `Option` | `x := a[len(a)-1]; a = a[:len(a)-1]` | O(1) | 06 |
| insert at i | `a.insert(i, x)` | `a.insert(i, x)` | `a = slices.Insert(a, i, x)` | O(n) | 02 |
| delete at i | `del a[i]` | `a.remove(i)` | `a = slices.Delete(a, i, i+1)` | O(n) | 02 |
| delete, order doesn't matter | `a[i] = a[-1]; a.pop()` | `a.swap_remove(i)` | `a[i] = a[len(a)-1]; a = a[:len(a)-1]` | O(1) | 02 |
| copy a part | `a[i:j]` | `a[i..j].to_vec()` | `slices.Clone(a[i:j])` | O(j-i) | 02 |
| view of a part | – | `&a[i..j]` | `a[i:j]` | O(1) | 02 |
| sort | `a.sort()` | `a.sort_unstable()` | `slices.Sort(a)` | O(n log n) | 02 |
| count down, then name | `key=lambda p: (-p.n, p.w)` | `sort_by` with `then_with` | `SortFunc` with `cmp.Or(cmp.Compare(y.n, x.n), cmp.Compare(x.w, y.w))` | O(n log n) | 02 |
| reverse | `a.reverse()` | `a.reverse()` | `slices.Reverse(a)` | O(n) | 02 |
| largest | `max(a)` | `a.iter().max()`, an `Option` | `slices.Max(a)`, panics if empty | O(n) | 02 |
| grid | `[[0] * m for _ in range(n)]` | `vec![vec![0; m]; n]` | `make([][]int, n)`, then `make` per row | O(nm) | 02 |
| first index with `a[i] >= x` | `bisect_left(a, x)` | `a.partition_point(\|&y\| y < x)` | `i, found := slices.BinarySearch(a, x)` | O(log n) | 03 |
| first index with `a[i] > x` | `bisect_right(a, x)` | `a.partition_point(\|&y\| y <= x)` | `sort.Search(len(a), func(i int) bool { return a[i] > x })` | O(log n) | 03 |

**Strings**

| Task | Python | Rust | Go | Cost | |
|---|---|---|---|---|---|
| letter as a number | `ord(s[i]) - ord('a')` | `(b[i] - b'a') as usize` | `s[i] - 'a'` | O(1) | 04 |
| count letters | `Counter(s)` | `[0; 26]` | `var count [26]int` | O(n) | 04 |
| build a string | `"".join(parts)` | `String` with `push_str` | `strings.Builder`, or `[]byte` | O(n) | 04 |
| reverse | `s[::-1]` | `s.chars().rev().collect()` | `[]byte(s)`, `slices.Reverse`, `string(b)` | O(n) | 04 |
| text and number | `int(t)`, `str(n)` | `t.parse()`, `n.to_string()` | `strconv.Atoi(t)`, `strconv.Itoa(n)` | O(n) | 04 |

**Maps and sets**

| Task | Python | Rust | Go | Cost | |
|---|---|---|---|---|---|
| count | `Counter(a)` | `*m.entry(k).or_insert(0) += 1` | `m[k]++` | O(1)* | 05 |
| group | `defaultdict(list)` | `m.entry(k).or_default().push(v)` | `m[k] = append(m[k], v)` | O(1)* | 05 |
| read, if it's there | `m.get(k)` | `m.get(&k)`, an `Option` | `v, ok := m[k]` | O(1)* | 05 |
| set | `set()`, `x in t` | `HashSet`, `t.contains(&x)` | `map[int]bool`, `t[x]` | O(1)* | 05 |
| pair as a key | `(r, c)` | `(r, c)` | `struct{ row, col int }`, `[2]int` | O(1)* | 05 |
| keys in order | `sorted(m)` | collect into a `Vec`, sort | `slices.Sorted(maps.Keys(m))` | O(n log n) | 05 |
| sorted map | `SortedDict` (package) | `BTreeMap` | sorted slice, or package `gods` | O(log n) with a tree | 03 |

**Stacks, queues, heaps**

| Task | Python | Rust | Go | Cost | |
|---|---|---|---|---|---|
| queue | `q.popleft()` | `q.pop_front()` | `x := q[0]; q = q[1:]` | O(1)* | 06 |
| both ends | `deque` | `VecDeque` | ring buffer, or a slice with two indexes | O(1)* | 06 |
| min-heap | `heappush(h, x)`, `heappop(h)` | `push(Reverse(x))`, `pop()` | `heap.Push(h, x)`, `heap.Pop(h).(int)` | O(log n) | 07 |
| max-heap | push `-x` | the default | `Less` with `>` | O(log n) | 07 |
| top of the heap | `h[0]` | `h.peek()` | `(*h)[0]` | O(1) | 07 |
| list to heap | `heapify(a)` | `BinaryHeap::from(a)` | `heap.Init(h)` | O(n) | 07 |

**Lists, trees, graphs**

| Task | Python | Rust | Go | Cost | |
|---|---|---|---|---|---|
| list node | `ListNode` or `None` | `Option<Box<ListNode>>` | `*ListNode` or `nil` | – | 08 |
| LRU cache | `OrderedDict` | map and arena | map and `container/list` | O(1)* | 08 |
| tree node | `TreeNode` or `None` | `Option<Rc<RefCell<TreeNode>>>` | `*TreeNode` or `nil` | – | 09 |
| inner recursion | `def walk(n):` | a separate `fn` | `var walk func(n *TreeNode)`, then assign | – | 09 |
| walk lazily | `yield` | `impl Iterator` | `iter.Seq[int]` | – | 09 |
| trie node | `dict` | `[Option<Box<Trie>>; 26]` | `[26]*Trie` | O(length) | 09 |
| neighbours | `defaultdict(list)` | `Vec<Vec<usize>>` | `[][]int` | O(V + E) | 10 |
| visited | `set()` | `vec![false; n]` | `make([]bool, n)` | O(1) | 10 |

**Numbers and tables**

| Task | Python | Rust | Go | Cost | |
|---|---|---|---|---|---|
| infinity | `math.inf` | `i32::MAX`, `i64::MAX` | `math.MaxInt` | – | 01 |
| whole division of `-7` by 2 | `-7 // 2` is -4 | -3 | -3 | – | 01 |
| remainder, never negative | `x % n` | `x.rem_euclid(n)` | `(x%n + n) % n` | – | 01 |
| count ones | `x.bit_count()` | `x.count_ones()` | `bits.OnesCount(uint(x))` | O(1) | 11 |
| memo | `@cache` | `HashMap` with a tuple | `map[state]int`, or a slice filled with -1 | O(1)* | 11 |
| rolling rows | `prev, cur = cur, prev` | `mem::swap(&mut prev, &mut cur)` | `prev, cur = cur, prev` | O(1) | 11 |

O(1)* means: on average, or averaged over many calls.

**The shift from Python.** You lose the ready-made tools: `Counter`, `deque`, `heapq`, `bisect`, `@cache`. Each has a Go pattern of one to ten lines, and after a few weeks you'll write them without thinking. In exchange, loops are cheap. The simple solution with two nested loops is often fast enough where Python needs a trick.

**The shift from Rust.** Ownership, `Option` and `usize` disappear from DSA code, and most solutions get shorter. What also disappears is the compiler that notices when two names mean the same data. Four of the traps below are exactly this: shared slices.

## Visualize it

```mermaid
flowchart TD
    A["What is the most frequent operation?"] --> B{"find something"}
    A --> C{"take the best<br/>or the next one"}
    A --> D{"follow<br/>connections"}
    B -- "by key" --> E["map"]
    B -- "by position" --> F["slice"]
    B -- "nearest value,<br/>range" --> G["sorted slice,<br/>binary search"]
    B -- "by prefix" --> H["trie"]
    C -- "newest" --> I["stack"]
    C -- "oldest" --> J["queue"]
    C -- "smallest or largest" --> K["heap"]
    D -- "way or distance" --> L["breadth first,<br/>Dijkstra"]
    D -- "only: connected?" --> M["union-find"]
```

**Reading the diagram:** ask for the operation that happens most often, not for the kind of data. Words can live in a map, in a trie or in a sorted slice. What you want to know about them decides.

## Common mistakes

These are the traps of the whole section. Read the list before an interview.

- **Storing `path` without a copy.** Later steps overwrite all stored results. → `slices.Clone(path)`.
- **`append(s[:i], …)` on a slice that is still needed.** It writes into `s`. → `s[:i:i]`, or clone ([lesson 02](02_slices_and_sorting_for_dsa.md)).
- **`prev = cur` for rows of a table.** Two names, one row. → Swap them ([lesson 11](11_advanced_structures.md)).
- **Sorting the caller's slice.** `slices.Sort(nums)` changes the input, and so does a heap built on it. → Clone if the order is still needed.
- **`h.Pop()` instead of `heap.Pop(h)`.** You get the last item, not the best one ([lesson 07](07_heaps_and_priority_queues.md)).
- **Relying on the order of a map.** Your solution is right in one run and wrong in the next. → Sort the keys, and break ties explicitly ([lesson 05](05_maps_and_sets.md)).
- **Writing to a nil map**, usually the inner one of a map of maps. → Create it when it's first needed.
- **`for _, x := range queue` while appending.** The loop sees only the first values. → `for len(queue) > 0` ([lesson 10](10_graphs_and_union_find.md)).
- **`return a - b` in a comparison.** It can overflow. → `cmp.Compare(a, b)` ([lesson 02](02_slices_and_sorting_for_dsa.md)).
- **Negative remainders.** `-1 % 5` is -1, and as an index it panics. → `(x%n + n) % n` ([lesson 01](01_complexity_and_dsa_in_go.md)).
- **`math.MaxInt + 1`.** It wraps around and becomes very small. → Check before you add.
- **`len(s)` as the number of characters.** It counts bytes. → `[]rune(s)` if the text isn't plain ASCII ([lesson 04](04_strings_and_bytes_for_dsa.md)).
- **A map where a slice would do.** For letters, cells and numbered nodes a slice is several times faster. → `[26]int`, `[]bool`.

## Interview corner

**Q1. How do you decide between a map and a slice?**

<details><summary>Answer</summary>

If the keys are small whole numbers without large gaps (letters, node numbers, cells), a slice or an array is faster, keeps the order and needs no hashing. For sparse or large keys, strings and structs, take a map. For very few items, a simple loop over a slice is as fast as a map lookup.
</details>

**Q2. Go has no sorted map. What do you say when a problem needs one?**

<details><summary>Answer</summary>

First ask whether the data really changes between the questions. If not, sort once and use binary search. If only the smallest or largest is needed, use a heap. If the data is small, keep a sorted slice with `slices.Insert`, which is O(n) but fast in practice. Otherwise name a balanced tree from a package, such as `gods` on LeetCode, and explain its O(log n) operations.
</details>

**Q3. Which slice traps do you check in your own code before you say "done"?**

<details><summary>Answer</summary>

Did I store a slice that changes later? Did I append to a part of a slice that somebody else still uses? Did I sort or change the caller's data? Did I forget to assign the result of `append`, `Insert` or `Delete`? Does everything work with an empty input?
</details>

**Q4. The limits say n ≤ 10⁵, and your idea needs two nested loops. What now?**

<details><summary>Answer</summary>

10¹⁰ steps are about a hundred times too many. Ask what the inner loop searches for. If it's a value, a map finds it in O(1). If it's the best of the earlier ones, a heap or a monotonic stack helps. If the data is or can be sorted, use binary search or two pointers. If the inner loop adds up a range, use prefix sums.
</details>

**Q5. When would you keep the same data in two structures, and what can go wrong?**

<details><summary>Answer</summary>

When two different questions must be fast, for example "points of a player" and "rank of a player". The danger is that the two copies drift apart. So hide both in a struct, change them only in its methods, and test sequences of operations against a simple slow version.
</details>

**Q6. Would you choose Go for a coding interview?**

<details><summary>Answer</summary>

If you apply for a Go job, yes. Otherwise use the language that you know best. Go's advantages are speed, simple pointers, 64-bit integers and few surprises in the syntax. Its price is more typing: no `Counter`, a heap with five methods, no sorted map. With the templates of section 3 in your head, that price is small.
</details>

## Exercises

Open `code/exercises/d12_choosing_the_right_structure/exercises.go`. Work against the clock this time. For each exercise: two minutes for operations, limits and structure, then write. If the time is over, look at the solution, and do the exercise again tomorrow without it.

### Exercise 1 — the most frequent numbers (easy, 10 minutes)

`topKFrequent(nums, k)` returns the `k` most frequent numbers in any order ([LeetCode 347](https://leetcode.com/problems/top-k-frequent-elements/), Medium). Name two solutions with different costs before you write one.

<details><summary>Solution</summary>

```go
func topKFrequent(nums []int, k int) []int {
	count := map[int]int{}
	for _, v := range nums {
		count[v]++
	}
	byCount := slices.SortedFunc(maps.Keys(count), func(a, b int) int {
		return cmp.Compare(count[b], count[a])
	})
	return byCount[:k]
}
```
Map and sorting: O(n + d log d) with d different numbers. A heap of size k lowers this to O(n + d log k). Buckets by frequency (`buckets[c]` holds all numbers that occur `c` times) give O(n).
</details>

### Exercise 2 — the longest rising subsequence (medium, 15 minutes)

`lengthOfLIS(nums)`: leave out any numbers you like, so that the rest rises strictly. How long can the rest be ([LeetCode 300](https://leetcode.com/problems/longest-increasing-subsequence/), Medium)? The test with 200,000 numbers is too much for O(n²). Hint: for each length, remember the smallest possible last number.

<details><summary>Solution</summary>

```go
func lengthOfLIS(nums []int) int {
	var tails []int // tails[i]: the smallest last value of a rising subsequence of length i+1
	for _, v := range nums {
		i, _ := slices.BinarySearch(tails, v)
		if i == len(tails) {
			tails = append(tails, v)
		} else {
			tails[i] = v
		}
	}
	return len(tails)
}
```
`tails` is always sorted, so binary search finds the place of `v`. Either `v` extends the longest subsequence, or it makes the end of a shorter one smaller, which helps later. `tails` itself isn't the subsequence, only its length is right.
</details>

### Exercise 3 — suggestions while you type (medium, 15 minutes)

`suggestedProducts(products, searchWord)` returns for each typed letter up to three products that start with the letters so far, in alphabetical order ([LeetCode 1268](https://leetcode.com/problems/search-suggestions-system/), Medium). A trie works. Find the version without one.

<details><summary>Solution</summary>

```go
func suggestedProducts(products []string, searchWord string) [][]string {
	sorted := slices.Sorted(slices.Values(products))
	out := make([][]string, len(searchWord))
	for i := range searchWord {
		prefix := searchWord[:i+1]
		first, _ := slices.BinarySearch(sorted, prefix) // words with this prefix start here
		sorted = sorted[first:]
		for _, p := range sorted[:min(3, len(sorted))] {
			if strings.HasPrefix(p, prefix) {
				out[i] = append(out[i], p)
			}
		}
	}
	return out
}
```
In a sorted slice, all words with the same prefix stand together, and the prefix itself would stand just before them. Each longer prefix can only start further right, so the slice may shrink. `slices.Sorted` returns a new slice and leaves the input alone.
</details>

### Exercise 4 — one person, several accounts (medium, 25 minutes)

Each account is a name followed by e-mail addresses. Accounts that share an address belong to the same person. `accountsMerge(accounts)` returns the merged accounts with sorted addresses ([LeetCode 721](https://leetcode.com/problems/accounts-merge/), Medium). Two people may have the same name.

<details><summary>Solution</summary>

```go
owner := map[string]int{} // address to the first account that has it
for i, account := range accounts {
	for _, address := range account[1:] {
		if first, ok := owner[address]; ok {
			parent[find(i)] = find(first)
		} else {
			owner[address] = i
		}
	}
}
addresses := map[int][]string{} // root account to all addresses of the group
for address, i := range owner {
	addresses[find(i)] = append(addresses[find(i)], address)
}
var out [][]string
for root, list := range addresses {
	slices.Sort(list)
	out = append(out, append([]string{accounts[root][0]}, list...))
}
return out
```
"Merge groups" is the signal for union-find, here over the account numbers, with `parent` and `find` from section 3. One map finds out who shares an address, the second one collects. The loop over a map gives a random order, so the sorting of the addresses isn't optional.
</details>

### Exercise 5 — a news feed (medium, 25 minutes)

`Twitter` with `PostTweet`, `Follow`, `Unfollow` and `GetNewsFeed`, which returns the 10 newest messages of a user and everybody they follow ([LeetCode 355](https://leetcode.com/problems/design-twitter/), Medium). Write down the four operations first. Which one is the difficult one, and which pattern of [lesson 07](07_heaps_and_priority_queues.md) is it?

<details><summary>Solution</summary>

```go
func (t *Twitter) GetNewsFeed(userId int) []int {
	h := &newest{}
	if own := t.tweets[userId]; len(own) > 0 {
		*h = append(*h, own)
	}
	for other := range t.follows[userId] {
		if list := t.tweets[other]; len(list) > 0 && other != userId {
			*h = append(*h, list)
		}
	}
	heap.Init(h)
	var feed []int
	for h.Len() > 0 && len(feed) < 10 {
		list := (*h)[0]
		feed = append(feed, list[len(list)-1].id)
		if len(list) == 1 {
			heap.Pop(h)
		} else {
			(*h)[0] = list[:len(list)-1] // the next older message of the same user
			heap.Fix(h, 0)
		}
	}
	return feed
}
```
The messages of each user are already sorted by time, so the feed is a merge of k sorted lists that stops after ten. The items of the heap are the slices themselves. `list[:len(list)-1]` makes a shorter view and copies nothing. The data: `tweets map[int][]tweet` and `follows map[int]map[int]bool`, and `Follow` has to create the inner map.
</details>

### Exercise 6 — change buses (hard, 30 minutes)

`routes[i]` lists the stops of bus `i`. `numBusesToDestination(routes, source, target)` returns the smallest number of buses you need, or -1 ([LeetCode 815](https://leetcode.com/problems/bus-routes/), Hard). "Fewest" says breadth first. But what are the nodes?

<details><summary>Solution</summary>

```go
taken := make([]int, len(routes)) // how many buses we have used when we sit in this one
var queue []int                   // of buses, not of stops
for _, bus := range busesAt[source] {
	taken[bus] = 1
	queue = append(queue, bus)
}
for len(queue) > 0 {
	bus := queue[0]
	queue = queue[1:]
	for _, stop := range routes[bus] {
		if stop == target {
			return taken[bus]
		}
		for _, next := range busesAt[stop] {
			if taken[next] == 0 {
				taken[next] = taken[bus] + 1
				queue = append(queue, next)
			}
		}
		delete(busesAt, stop) // every stop has to be looked at only once
	}
}
return -1
```
The nodes are the **buses**, since they are what you count. Two buses are neighbours if they share a stop, and the map `busesAt` (stop to buses) finds these neighbours. All buses at the start go into the queue together. Without the `delete`, a stop with many buses would be searched again for each of them.
</details>

## Recap

- Write down the operations, read the limits, then choose. The most frequent operation decides.
- Slices and maps solve most problems. Learn the signals for the others.
- Eight templates carry you through most interviews. Practise them until they take two minutes.
- When one structure isn't enough, keep two and change both in the same method.
- The typical Go mistakes are shared slices, map order, `h.Pop()`, and nil maps.
- What Go lacks: sorted map, set, deque, `Counter`, `@cache`. You know the pattern for each.

## Go deeper

- [How to practise](../../08-dsa/00_how_to_practice.md) and the [problem tracker](../../08-dsa/problems.md) of the DSA track — a plan for the next weeks. Solve each pattern once in Python and once in Go.
- [Choosing the right structure in Rust](../../09-rust/05-data-structures/13_choosing_the_right_structure.md) and [in Python](../../01-python/04-data-structures/10_choosing_the_right_structure.ipynb) — the same question, two other toolboxes.
- [Generic collection types for Go](https://github.com/golang/go/issues/80590) — sets, sorted maps and a generic heap were accepted for `golang.org/x/exp` (as of December 2026). They may reach the standard library in Go 1.29 at the earliest.
- [NeetCode roadmap](https://neetcode.io/roadmap) — a map of problem patterns, and which one to learn before which.
- [SliceTricks](https://go.dev/wiki/SliceTricks) — the classic collection of slice patterns. Most of them are now functions of the package `slices`.
- LeetCode, a mixed round without a hint about the pattern: [Majority Element](https://leetcode.com/problems/majority-element/) (Easy) · [Product of Array Except Self](https://leetcode.com/problems/product-of-array-except-self/) (Medium) · [Rotate Image](https://leetcode.com/problems/rotate-image/) (Medium) · [Decode String](https://leetcode.com/problems/decode-string/) (Medium) · [Word Break](https://leetcode.com/problems/word-break/) (Medium) · [Reorganize String](https://leetcode.com/problems/reorganize-string/) (Medium) · [Trapping Rain Water](https://leetcode.com/problems/trapping-rain-water/) (Hard).

**Next:** the [DSA track](../../08-dsa/README.md) with Go as your language. Each lesson there has a section "In Go" with templates. If you came here early, go on with [Goroutines and channels](../02-intermediate/03_goroutines_and_channels.md).
