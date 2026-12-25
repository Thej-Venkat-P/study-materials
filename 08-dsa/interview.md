# DSA interview questions — explain your choices, not only your code

**08 · DSA › Interview bank** · 57 questions · Level: Core · updated: 2026-12-26

**How to use this.** Answer each question **aloud** before you open the answer, as if someone were listening. These are not definitions to memorise. They are the things interviewers ask *around* the code: why this structure, what does it cost, what if the input changes? Each answer names the lesson that teaches the topic; if yours was shaky, go back there and solve one problem from its practice list. Every lesson also has its own "Interview corner" with questions about its details.

**Levels:** [Basic](#basic) (Q1–Q18) · [Intermediate](#intermediate) (Q19–Q41) · [Advanced](#advanced) (Q42–Q57) · [Where to practise](#where-to-practise)

**A good spoken answer** has three parts: the choice, the reason, and the price. "A hash map, because I only need exact lookups; it costs O(n) extra memory."

---

## Basic

**Q1. The interviewer has just read you a problem. What do you do in the first three minutes?**

<details><summary>Answer</summary>

Don't code yet. Repeat the problem in your own words, ask two or three questions that could change the solution (How large is n? Negative numbers or duplicates? What should I return if there is no answer?), and work through one small example by hand. Then state the brute force with its cost: "Checking every pair is O(n²)." It shows that you understood the task and gives you something to improve.

Lesson: [How to practise DSA](00_how_to_practice.md)
</details>

**Q2. When do you talk about complexity, and what exactly do you say?**

<details><summary>Answer</summary>

Three times: with the brute force, with the better idea **before** coding it, and at the end. Name the variables ("n words of length at most L"), give time *and* extra space, and add the reason in half a sentence: "O(n log n), because the sort dominates; O(n) extra for the dictionary." A bare "O(n)" invites the question "What is n?".

Lesson: [Complexity analysis](01_complexity_analysis.ipynb)
</details>

**Q3. The constraints say n ≤ 100 000. What does that tell you? And n ≤ 20?**

<details><summary>Answer</summary>

A judge allows roughly 10⁷ to 10⁸ simple steps. For n = 10⁵, O(n²) means 10¹⁰ steps: too slow. So look for O(n) or O(n log n): hashing, two pointers, a sliding window, sorting, a heap, binary search. A limit of n ≤ 20 points the other way: 2²⁰ is about a million, so trying all subsets (backtracking or a bitmask) is probably intended.

Lessons: [How to practise DSA](00_how_to_practice.md), [Complexity analysis](01_complexity_analysis.ipynb)
</details>

**Q4. "Your solution uses O(1) extra space." Is that true if it is recursive? If it sorts the input?**

<details><summary>Answer</summary>

Not necessarily. Every open recursive call occupies a stack frame, so recursion of depth d costs O(d) space: O(log n) for a balanced tree, O(n) for a chain. Python's `list.sort()` may use up to O(n) temporary memory. By convention the output doesn't count as extra space, but say so. And if you sort in place, you have changed the caller's data: ask whether that is allowed.

Lessons: [Complexity analysis](01_complexity_analysis.ipynb), [Sorting algorithms](07_sorting_algorithms.ipynb)
</details>

**Q5. Array or linked list: when does the linked list really win?**

<details><summary>Answer</summary>

When you insert or remove at a place you **already hold a reference to**: O(1), no shifting. The classic case is an LRU cache, where a hash map points straight at the nodes. For nearly everything else the array wins: O(1) access by index, less memory per item, and neighbouring items sit next to each other in memory, which processors read much faster. Finding a position in a linked list is O(n), so "insertion is O(1)" is only half the story.

Lesson: [Linked lists](08_linked_lists.ipynb)
</details>

**Q6. Hash-table lookups are "O(1) on average". What does the phrase hide?**

<details><summary>Answer</summary>

Three things. The worst case is O(n), if many keys land in the same place. Hashing the key costs time too: O(L) for a string of length L. And the table must occasionally be rebuilt as it grows, so an insertion is O(1) only when averaged over many. For interview purposes "O(1) average, O(n) worst case" is the right sentence.

Lesson: [Hashing](03_hashing.ipynb)
</details>

**Q7. This function is too slow for a list of 100 000 items. Which line is the problem?**

```python
def first_repeat(items):
    seen = []
    for x in items:
        if x in seen:
            return x
        seen.append(x)
    return None
```

<details><summary>Answer</summary>

`if x in seen`: membership in a **list** scans it from the front, so the loop is O(n²). Make `seen` a `set` and use `seen.add(x)`: O(n) on average. The condition is that the items are hashable. If they are lists, convert them to tuples first.

Lessons: [Complexity analysis](01_complexity_analysis.ipynb), [Hashing](03_hashing.ipynb)
</details>

**Q8. Name four Python operations that look cheap but aren't.**

<details><summary>Answer</summary>

- `lst.pop(0)` and `lst.insert(0, x)` shift every element: O(n). Use `collections.deque`.
- `lst[a:b]` and `s[1:]` copy: a recursive function that slices its input turns O(n) into O(n²).
- `x in lst`, `min(lst)`, `lst.count(x)` inside a loop: O(n) each time.
- Building a string with `s += piece` in a loop can copy everything built so far. Collect the pieces and use `"".join(pieces)`.

Lesson: [Complexity analysis](01_complexity_analysis.ipynb)
</details>

**Q9. Solve Two Sum in three ways and compare them.**

<details><summary>Answer</summary>

1. **All pairs:** O(n²) time, O(1) space. Fine as a first statement.
2. **Sort, then two pointers from both ends:** O(n log n) time. But sorting loses the original indexes, so you must sort (value, index) pairs. It is the best choice when the array is already sorted, because then it needs O(1) extra space.
3. **Hash map from value to index:** for each `x`, look up `target − x`, *then* store `x`. O(n) time, O(n) space. The order matters: storing first would pair an element with itself.

Lessons: [Hashing](03_hashing.ipynb), [Two pointers](04_two_pointers.ipynb)
</details>

**Q10. Does binary search need a sorted array?**

<details><summary>Answer</summary>

It needs a yes/no question whose answers change **once** along the search range: no, no, no, yes, yes. A sorted array gives you such a question ("is this element ≥ x?"), but so do others: "Can we ship everything within d days?" is false for small d and true from some d on. That is "binary search on the answer", and no array is needed at all.

Lesson: [Binary search](06_binary_search.ipynb)
</details>

**Q11. Name a problem that needs a stack, one that needs a queue and one that needs a double-ended queue.**

<details><summary>Answer</summary>

- **Stack** (last in, first out): matching brackets. The most recently opened bracket must be closed first. Also undo, and depth-first search without recursion.
- **Queue** (first in, first out): breadth-first search. Nodes must be processed in the order of their distance.
- **Deque:** the maximum of every sliding window. Old indexes leave at the front, and useless smaller values leave at the back.

In Python use a list as a stack and `collections.deque` for the other two.

Lesson: [Stacks, queues and monotonic structures](09_stacks_queues_and_monotonic_structures.ipynb)
</details>

**Q12. BFS or DFS? Give me your rule of thumb.**

<details><summary>Answer</summary>

**BFS** when the question says "fewest steps", "shortest" or "nearest" and all edges cost the same: it visits nodes in order of distance. **DFS** when you must explore everything or carry information along a path: components, cycles, topological order, all paths. Both are O(V + E). Memory differs: BFS stores the widest layer, DFS the deepest path. If edges have different costs, neither is enough: use Dijkstra.

Lesson: [Graphs fundamentals](14_graphs_fundamentals.ipynb)
</details>

**Q13. Your tree traversal works. What must you change to run it on a general graph?**

<details><summary>Answer</summary>

Add a **visited** set. In a tree there is exactly one path to each node, so you can't come back; in a graph with cycles the same code runs forever. Mark a node when you *add* it to the queue, not when you take it out, or it can be queued many times. Also start a search from every unvisited node, since a graph may have several components, while a tree is always connected.

Lessons: [Trees and traversals](11_trees_and_traversals.ipynb), [Graphs fundamentals](14_graphs_fundamentals.ipynb)
</details>

**Q14. When is "sort it first" a good opening move?**

<details><summary>Answer</summary>

When order makes neighbours meaningful: duplicates become adjacent, overlapping intervals follow each other, two pointers and binary search become possible. The price is O(n log n), and the original positions are lost unless you sort (value, index) pairs. If the brute force is O(n²), sorting is almost free by comparison. If a hash map already gives O(n), it isn't.

Lessons: [Sorting algorithms](07_sorting_algorithms.ipynb), [Two pointers](04_two_pointers.ipynb)
</details>

**Q15. What is a heap good at, and what can't it do?**

<details><summary>Answer</summary>

Good at: giving you the smallest item again and again while items keep arriving. Push and pop are O(log n), reading the minimum is O(1), and building from a list is O(n). Bad at: finding or removing an arbitrary item (O(n)), listing the items in sorted order without popping them all, and telling you the maximum of a min-heap. If you need several of these at once, use a sorted container.

Lesson: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb)
</details>

**Q16. You've finished the code. Which cases do you test before you say "done"?**

<details><summary>Answer</summary>

First trace one normal example line by line, reading what the code *says* and not what you meant. Then the edges that apply: empty input, one element, all elements equal, answer at the very beginning or end, no answer at all, negative numbers, and the largest allowed values. Say what you expect *before* you trace each one. Finding your own bug here counts in your favour.

Lesson: [How to practise DSA](00_how_to_practice.md)
</details>

**Q17. Subarray, subsequence, subset: why does the exact word matter?**

<details><summary>Answer</summary>

Each word means a different search space, and so a different pattern:
- **Subarray / substring:** contiguous. There are about n²/2. Think sliding window or prefix sums.
- **Subsequence:** keeps the order but may skip items. There are 2ⁿ. Think dynamic programming, sometimes greedy.
- **Subset:** order doesn't matter, so you may sort first. Think backtracking, bitmask or knapsack-style DP.

If the statement is unclear, ask: "Do the elements have to be next to each other?"

Lessons: [Sliding window](05_sliding_window.ipynb), [Recursion and backtracking](10_recursion_and_backtracking.ipynb), [Dynamic programming patterns](21_dynamic_programming_patterns.ipynb)
</details>

**Q18. What must every recursive function have, and how do you find its cost?**

<details><summary>Answer</summary>

A **base case** that answers directly, and a **recursive case** whose input is strictly smaller. For the cost, draw the call tree: number of calls × work per call. Two calls on half the input with O(n) work to combine them give O(n log n); two calls on n − 1 give O(2ⁿ). The space is the **depth** of the tree, not the number of calls.

Lessons: [Recursion and backtracking](10_recursion_and_backtracking.ipynb), [Complexity analysis](01_complexity_analysis.ipynb)
</details>

---

## Intermediate

**Q19. "What if the data doesn't fit in memory?"**

<details><summary>Answer</summary>

Ask first what has to come out. If the answer is small (a sum, a count, the top 100), read the file in **one pass** and keep only a small summary. If the output is as large as the input, as in sorting, use **external sorting**: sort chunks that fit, write each to disk, then merge all the sorted files with a heap that holds one item per file. If you need to group or remove duplicates, **partition by hash**: write each record to file `hash(key) % 100`. Equal keys then share a file, and each file fits in memory.

Lessons: [Sorting algorithms](07_sorting_algorithms.ipynb), [Heaps and priority queues](13_heaps_and_priority_queues.ipynb)
</details>

**Q20. "What if the input is a stream and you can never go back?"**

<details><summary>Answer</summary>

Ask what must be available at any moment, and keep a structure of bounded size for exactly that:
- the k largest so far → a min-heap of size k;
- the median so far → two heaps (these grow with the stream);
- a maximum over the last k items → a monotonic deque;
- a uniformly random sample → reservoir sampling;
- the most frequent items, approximately → a sketch such as Count–Min plus a heap.

Then say what you give up: exact distinct counts and exact quantiles can't be kept in constant memory.

Lessons: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb), [Bit manipulation and math](22_bit_manipulation_and_math.ipynb)
</details>

**Q21. "What if the same array gets a million queries?"**

<details><summary>Answer</summary>

Move the work from the query to a **preparation step**. For range sums, prefix sums cost O(n) once and O(1) per query. For range minimum, a sparse table. For "is x present?", a set, or a sorted array with binary search. Then ask the decisive question: **does the array change between queries?** If it does, precomputed answers go stale, and you need a Fenwick or segment tree with O(log n) for both operations. Do the comparison aloud: q · n against n + q.

Lessons: [Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb), [Advanced data structures](23_advanced_data_structures.ipynb)
</details>

**Q22. "The input is already sorted." What does that buy you?**

<details><summary>Answer</summary>

Usually a better bound or less memory. Search drops from O(n) to O(log n). Pair problems need O(1) space with two pointers instead of a hash map. Duplicates are neighbours. Two sorted lists merge in linear time. Interviewers rarely mention sorting by accident, so if your solution doesn't use it, look again.

Lessons: [Two pointers](04_two_pointers.ipynb), [Binary search](06_binary_search.ipynb)
</details>

**Q23. The interviewer adds: "The input may contain duplicates." Which solutions break?**

<details><summary>Answer</summary>

- A map from value to index keeps only the last index. Store counts or lists of indexes if you need all of them.
- 3Sum and subset or permutation generators report the same answer several times: sort first and skip equal neighbours **on the same level**.
- Binary search finds *some* occurrence: use the lower and upper bound for the first and last one.
- Search in a rotated sorted array can lose the ability to tell which half is sorted, and degrades to O(n).
- A BST needs a rule: equal keys to one side, or a count in the node.

Lessons: [Two pointers](04_two_pointers.ipynb), [Binary search](06_binary_search.ipynb), [Recursion and backtracking](10_recursion_and_backtracking.ipynb)
</details>

**Q24. Hash map or sorting: how do you choose when both solve the problem?**

<details><summary>Answer</summary>

Compare time, memory and what else you need. The hash map gives O(n) average time but O(n) memory, and no order. Sorting gives O(n log n), can work in place, has no bad-luck worst case, and leaves the data ordered for later steps. Choose hashing for exact matches and counts. Choose sorting for "closest", "next larger" or ranges, or when memory is tight. For small n, take the simpler code.

Lessons: [Hashing](03_hashing.ipynb), [Sorting algorithms](07_sorting_algorithms.ipynb)
</details>

**Q25. Find the k largest of n numbers. Compare sorting, a heap and quickselect.**

<details><summary>Answer</summary>

| Method | Time | Extra space | Good when |
|---|---|---|---|
| sort | O(n log n) | up to O(n) | n is small, or you need everything in order |
| min-heap of size k | O(n log k) | O(k) | k is small, or the data is a stream |
| quickselect | O(n) average, O(n²) worst | O(1) | the data is in memory and may be reordered |

A common slip: for the k **largest** you keep a **min**-heap, because the item you want to throw out is the smallest of the current k.

Lessons: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb), [Sorting algorithms](07_sorting_algorithms.ipynb)
</details>

**Q26. "Longest subarray with sum at most k." Sliding window or prefix sums?**

<details><summary>Answer</summary>

Ask about negative numbers. If all values are ≥ 0, a longer window never has a smaller sum, so a sliding window works: O(n) time, O(1) space. With negative values that logic fails, because a window that is too large may become valid again by growing. Then you need prefix sums: with a hash map for "exactly k", or with a sorted or monotonic structure for "at most k". The word "contiguous" alone doesn't decide it.

Lessons: [Sliding window](05_sliding_window.ipynb), [Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb)
</details>

**Q27. When is a sorted container better than both a dict and a heap?**

<details><summary>Answer</summary>

When items come and go **and** you ask about order: the nearest value to x, how many items are smaller than x, the k-th smallest, everything between a and b. A dict knows only exact keys; a heap knows only its minimum. Examples: booking calendars, a sliding-window median, a leaderboard. In Python use `sortedcontainers.SortedList` (LeetCode has it), in Rust `BTreeMap` or `BTreeSet`, in Java `TreeMap`. Cost: roughly O(log n) per operation, with larger constants than a dict.

Lessons: [Binary search trees](12_binary_search_trees.ipynb), [Advanced data structures](23_advanced_data_structures.ipynb)
</details>

**Q28. There is a `while` inside your `for`. Convince me it's O(n).**

<details><summary>Answer</summary>

Count the **total** work of the inner loop over the whole run instead of its worst case per step. In a sliding window the left pointer only moves right, at most n times in all. In a monotonic stack every element is pushed once and popped at most once. In KMP the match length can't fall more often than it has risen. So the total is at most 2n steps. This is amortised analysis. The sentence to say is: "Each element enters once and leaves at most once."

Lessons: [Sliding window](05_sliding_window.ipynb), [Stacks, queues and monotonic structures](09_stacks_queues_and_monotonic_structures.ipynb)
</details>

**Q29. Pattern drill, part 1. Name the pattern for each line.**

1. Shortest substring that contains all the letters of t.
2. For each day, how long until a warmer day?
3. Smallest eating speed that finishes all the bananas in h hours.
4. Number of subarrays whose sum is exactly k, negatives allowed.
5. Find the duplicate number without extra memory and without changing the array.

<details><summary>Answer</summary>

1. "Shortest substring" + a condition → **sliding window** with counts.
2. "Next greater element" → **monotonic stack** of indexes.
3. "Smallest value that works", and a larger speed also works → **binary search on the answer**.
4. "Exactly k" with negative numbers → **prefix sums + hash map**.
5. Values 1 … n act as pointers to indexes → **fast and slow pointers** (cycle detection).

Lessons: [Sliding window](05_sliding_window.ipynb), [Stacks](09_stacks_queues_and_monotonic_structures.ipynb), [Binary search](06_binary_search.ipynb), [Prefix sums](02_arrays_and_prefix_sums.ipynb), [Two pointers](04_two_pointers.ipynb)
</details>

**Q30. Pattern drill, part 2. Name the pattern for each line.**

1. Can all courses be finished, given their prerequisites?
2. Fewest coins that make up an amount.
3. Minimum number of rooms for a list of meetings.
4. All ways to split a string into palindromes.
5. Merge user accounts that share an e-mail address.

<details><summary>Answer</summary>

1. Dependencies → **topological sort**; a cycle means "no".
2. "Fewest … that make up", items reusable, choices overlap → **dynamic programming**. Greedy fails for some coin sets.
3. Overlapping intervals → sort the starts + **min-heap of end times**, or a sweep over events.
4. "All ways" → **backtracking**. The output itself can be exponential.
5. Grouping by shared members → **union–find**, or connected components with DFS.

Lessons: [Topological sort and union–find](15_topological_sort_and_union_find.ipynb), [Dynamic programming fundamentals](20_dynamic_programming_fundamentals.ipynb), [Intervals and sweep line](18_intervals_and_sweep_line.ipynb), [Recursion and backtracking](10_recursion_and_backtracking.ipynb)
</details>

**Q31. "Find the shortest path." What do you ask before choosing the algorithm?**

<details><summary>Answer</summary>

Ask about the **edge weights** and the **number of sources**:

| Situation | Algorithm | Time |
|---|---|---|
| all weights equal | BFS | O(V + E) |
| weights 0 or 1 | 0-1 BFS with a deque | O(V + E) |
| non-negative weights | Dijkstra with a heap | O((V + E) log V) |
| some negative weights | Bellman–Ford | O(V · E) |
| between all pairs, V up to about 400 | Floyd–Warshall | O(V³) |
| directed graph without cycles | relax in topological order | O(V + E) |

If there are many sources but you need only the nearest one, start BFS or Dijkstra from all of them at once.

Lesson: [Shortest paths and minimum spanning trees](16_shortest_paths_and_mst.ipynb)
</details>

**Q32. Union–find or BFS/DFS for connectivity?**

<details><summary>Answer</summary>

If the graph is given once and you ask once, BFS or DFS is simplest: O(V + E). If edges **arrive over time** and you ask "are a and b connected?" in between, use union–find: nearly O(1) per operation, no re-traversal. It is also what Kruskal's algorithm needs. Its limits: it can't remove edges, it doesn't give you the path, and it ignores edge directions.

Lesson: [Topological sort and union–find](15_topological_sort_and_union_find.ipynb)
</details>

**Q33. Backtracking or dynamic programming?**

<details><summary>Answer</summary>

Look at the **question**. "List all…" needs backtracking, because every solution must be produced. "How many…", "the best…", "is it possible…" often allow DP, because only a number is asked. Then check for **overlap**: if different choices lead to the same remaining problem (same index, same remaining amount), caching pays off. If the state must contain the full history, as when a path marks grid cells as used, there is little overlap and DP doesn't help.

Lessons: [Recursion and backtracking](10_recursion_and_backtracking.ipynb), [Dynamic programming fundamentals](20_dynamic_programming_fundamentals.ipynb), [Dynamic programming patterns](21_dynamic_programming_patterns.ipynb)
</details>

**Q34. You have a greedy idea. How do you find out whether it is right?**

<details><summary>Answer</summary>

Try to **break it** with small inputs first. Example: "always take the largest coin" with coins 1, 3, 4 and amount 6 gives 4 + 1 + 1, but 3 + 3 is better. If you can't break it, look for an **exchange argument**: take any optimal solution, swap its first choice for the greedy one, and show that it gets no worse. If you find neither quickly, say so and use DP, which tries all the choices.

Lesson: [Greedy algorithms](19_greedy_algorithms.ipynb)
</details>

**Q35. How do you get from a slow recursion to a DP in an interview, step by step?**

<details><summary>Answer</summary>

1. Write the brute-force recursion: "at index i, take it or skip it".
2. List the arguments that change. They are the **state**.
3. Cache on them (`@lru_cache`, or a dict). The time is now number of states × work per state.
4. If asked for more, turn it into a loop: fill the table from the base cases upwards.
5. If each row needs only the previous one, keep one row.

You can stop after step 3 with a correct, fast solution, which is why this order is safe.

Lesson: [Dynamic programming fundamentals](20_dynamic_programming_fundamentals.ipynb)
</details>

**Q36. (Python) What does this print, and what is the fix?**

```python
grid = [[0] * 3] * 3
grid[0][0] = 1
print(grid)
```

<details><summary>Answer</summary>

`[[1, 0, 0], [1, 0, 0], [1, 0, 0]]`. The outer `* 3` copies the **reference**, so all three rows are the same list. Write `[[0] * 3 for _ in range(3)]`, which builds a new row each time. The inner `[0] * 3` is harmless, because integers are immutable. The bug is common in grid and DP problems, and it shows up as a whole column changing at once.

Lessons: [Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb), [Graphs fundamentals](14_graphs_fundamentals.ipynb)
</details>

**Q37. (Python) `heapq` works on numbers but crashes with `TypeError` on your `(priority, node)` tuples. Why?**

<details><summary>Answer</summary>

Tuples are compared item by item. When two priorities are **equal**, Python compares the nodes, and your class has no `<`. Add a unique counter in the middle: `(priority, next(counter), node)` with `itertools.count()`. The tie is then always decided before the node is reached, and equal priorities come out in the order they went in. Small tests without ties hide this bug.

Lesson: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb)
</details>

**Q38. (Python) Your recursive DFS passes the examples and fails on the largest test with `RecursionError`. What are your options?**

<details><summary>Answer</summary>

CPython limits the recursion depth to 1 000 by default, and a chain-shaped input goes deeper than that. Options, best first: rewrite with an **explicit stack**; use **BFS** if order doesn't matter; or raise the limit with `sys.setrecursionlimit`, which is quick but only moves the wall. Mention the depth when you present a recursive solution: "The depth is the height of the tree, up to n if it is a chain."

Lessons: [Recursion and backtracking](10_recursion_and_backtracking.ipynb), [Trees and traversals](11_trees_and_traversals.ipynb)
</details>

**Q39. (Python) What do you have to watch out for with `@lru_cache` on a DP function?**

<details><summary>Answer</summary>

- **Arguments must be hashable.** Pass indexes or tuples, not lists.
- **The function must depend only on its arguments.** If it reads a list that changes, cached answers go stale.
- **Memory:** `maxsize=None` keeps every state. The default keeps 128 and may silently recompute.
- **Recursion depth** still applies.
- On a **method**, the cache holds on to `self` and lives as long as the class. Define the cached function inside the method instead.

Lessons: [Dynamic programming fundamentals](20_dynamic_programming_fundamentals.ipynb), [Recursion and backtracking](10_recursion_and_backtracking.ipynb)
</details>

**Q40. (Rust) Why are Rust solutions on LeetCode full of `as usize` and `as i64`?**

<details><summary>Answer</summary>

LeetCode's signatures use `i32`, but indexes must be `usize`, and sums or products can exceed `i32`. Two typical bugs: `i - 1` with `i: usize` equal to 0 panics in a debug build and wraps to a huge number in release; and `a * b` overflows although both fit. Convert once at the top, compare as `j + k <= i` instead of `j <= i - k`, use `checked_sub` for neighbours in a grid, and compute sums in `i64`.

Lessons: [Complexity analysis](01_complexity_analysis.ipynb), Rust track: [Complexity and DSA in Rust](../09-rust/05-data-structures/01_complexity_and_dsa_in_rust.md)
</details>

**Q41. (Rust) How do you get a min-heap, and how do you put floats into a heap?**

<details><summary>Answer</summary>

`BinaryHeap` is a **max**-heap. Wrap the items in `std::cmp::Reverse` to turn the order around: `heap.push(Reverse((dist, node)))`. Floats don't implement `Ord`, because NaN can't be ordered, so `BinaryHeap<f64>` doesn't compile. Either scale to integers or write a small wrapper type whose `Ord` uses `f64::total_cmp`. In Python it is the other way round: `heapq` is a min-heap, and people push negated numbers for a max-heap. Since Python 3.14 there are also `heapq.heappush_max` and its relatives.

Lessons: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb), Rust track: [Heaps and priority queues](../09-rust/05-data-structures/08_heaps_and_priority_queues.md)
</details>

---

## Advanced

**Q42. "Can you do better?" How do you know when the answer is no?**

<details><summary>Answer</summary>

Look for a **lower bound**. If every input element can change the answer, you must read them all: Ω(n). If the output has size m, you need Ω(m), so listing all subsets can't be faster than 2ⁿ. Sorting by comparisons needs Ω(n log n). If your solution meets the bound, say so: "We have to look at every element at least once, so O(n) is optimal; I could still reduce the memory." If it doesn't, name the gap and the repeated work that might close it.

Lessons: [Complexity analysis](01_complexity_analysis.ipynb), [Sorting algorithms](07_sorting_algorithms.ipynb)
</details>

**Q43. Two solutions are both O(n log n), but one runs five times faster. How can that be?**

<details><summary>Answer</summary>

Big-O drops constants, and constants are real. Common causes: **memory layout** (an array is read in order, tree nodes are scattered and cause cache misses), **language level** (in CPython, `sorted` runs in C while your heap loop is interpreted), **allocation** (one buffer against millions of small objects), and **the data** (Python's sort is O(n) on input that is already ordered). For small n even an O(n²) insertion sort wins, which is why library sorts use it for short runs. Measure before you decide.

Lessons: [Complexity analysis](01_complexity_analysis.ipynb), [Sorting algorithms](07_sorting_algorithms.ipynb)
</details>

**Q44. Return the ten most frequent search terms of the last hour, at any time. Design it.**

<details><summary>Answer</summary>

Start simple: a dict of counts plus a queue of (time, term). When a term is older than one hour, decrease its count. The top ten come from `heapq.nlargest` over the dict.

Then scale it. Storing every event is expensive, so **bucket by minute**: 60 dicts of counts and a running total. When a minute ends, subtract the oldest bucket. The precision is now one minute; say that. If there are too many distinct terms, use a **Count–Min sketch** (fixed memory, overestimates slightly) with a small heap of candidates. Across servers, send each term to a machine chosen by its hash, so that its count is complete there, and merge the local top tens.

Lessons: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb), [Hashing](03_hashing.ipynb)
</details>

**Q45. The data is spread over 100 machines. How do you find the global top k? And the global median?**

<details><summary>Answer</summary>

**Top k:** easy if each item lives on one machine. Every machine sends its own top k, and one node merges 100 · k items with a heap. Nothing else can be in the global top k. If the *counts* of one key are spread over machines, local top lists are not enough: regroup by key first.

**Median:** you can't combine local medians. Binary-search the **value**: broadcast a guess, each machine returns how many of its numbers are below it, add up the counts, and adjust. About 32 rounds settle it for 32-bit integers, and almost no data moves.

Lessons: [Heaps and priority queues](13_heaps_and_priority_queues.ipynb), [Binary search](06_binary_search.ipynb)
</details>

**Q46. You've built an LRU cache with a dict and a doubly linked list. Now several threads use it, and entries should expire. What changes?**

<details><summary>Answer</summary>

**Threads:** even `get` changes the list (it moves the node to the front), so a plain read lock isn't enough. The simple solution is one lock around both operations. To reduce waiting, split the cache into shards by key hash, each with its own lock, at the price of an LRU order that is only approximate.

**Expiry:** store an expiry time in each entry and check it on `get` (lazy removal). If stale entries must not occupy memory, add a heap ordered by expiry time or a periodic sweep. State the invariant you protect: every key in the dict has exactly one node in the list, and the other way round.

Lessons: [Linked lists](08_linked_lists.ipynb), system design track: [Caching](../10-system-design/01-fundamentals/04_caching.md)
</details>

**Q47. Autocomplete works for 10 000 words. What breaks at 100 million?**

<details><summary>Answer</summary>

Memory first: one Python object per trie node is far too much. Options are a compressed (radix) trie, arrays instead of objects, or a sorted list of terms with binary search for the prefix range. Next, latency: walking a whole subtree for a short prefix such as "a" is slow, so store the **top k at every node** and rebuild them offline from the logs. Finally, distribution: split by prefix and cache the most popular prefixes, since the traffic is very uneven.

Lesson: [Tries](17_tries.ipynb)
</details>

**Q48. Updates and range queries arrive mixed, 10⁵ of each. Walk me through your choice.**

<details><summary>Answer</summary>

A plain list makes each query O(n), prefix sums make each update O(n): both end near 10¹⁰ steps. I need both operations in O(log n). For sums or counts with single-element updates, a **Fenwick tree**: ten lines, n + 1 numbers. For min or max, or a custom merge, a **segment tree**, because Fenwick needs an operation that can be undone. If whole ranges are updated, a segment tree with **lazy propagation**. If all updates come before all queries, none of this: a difference array does it in O(n + q).

Lesson: [Advanced data structures](23_advanced_data_structures.ipynb)
</details>

**Q49. Cheapest flight with at most k stops. Why does plain Dijkstra give wrong answers?**

<details><summary>Answer</summary>

Dijkstra settles each city once, with its cheapest cost. But a cheap route may use too many flights, while a more expensive route with fewer flights is the only one that can still reach the goal. The cost alone doesn't describe the situation. Make the **state** (city, flights used), or run Bellman–Ford for exactly k + 1 rounds, reading from a copy of the previous round so that one round adds only one flight. The general lesson: when a constraint is added, ask whether it belongs in the state.

Lesson: [Shortest paths and minimum spanning trees](16_shortest_paths_and_mst.ipynb)
</details>

**Q50. Prove that picking the interval that ends first maximises the number of non-overlapping intervals.**

<details><summary>Answer</summary>

Exchange argument. Let g be the interval that ends first, and take any optimal solution. Its first interval f ends no earlier than g. Replace f by g: everything after f starts after f ends, hence also after g ends, so the result is still valid and has the same size. So some optimal solution starts with g. Remove everything that overlaps g and repeat the argument on the rest.

"Shortest first" and "earliest start first" both fail; have a small counterexample ready for each.

Lessons: [Greedy algorithms](19_greedy_algorithms.ipynb), [Intervals and sweep line](18_intervals_and_sweep_line.ipynb)
</details>

**Q51. Visit all of n ≤ 15 cities exactly once at the lowest total cost. Trying all orders is too slow. What is the state?**

<details><summary>Answer</summary>

15! is about 1.3 · 10¹², too many. But for the remaining trip only two things matter: **which** cities have been visited (not in which order) and **where** you are now. That gives 2ⁿ · n states. Store the visited set as a bitmask, so it can index an array. Each state tries n next cities: O(2ⁿ · n²), about 7 million steps for n = 15. Whenever n is at most about 20 and the order of the past doesn't matter, think of a bitmask DP.

Lessons: [Dynamic programming patterns](21_dynamic_programming_patterns.ipynb), [Bit manipulation and math](22_bit_manipulation_and_math.ipynb)
</details>

**Q52. Could you use several CPU cores for this problem?**

<details><summary>Answer</summary>

Check whether parts can be computed independently and then **merged**. Sums, counts, top k and word counts work well: split the input, solve each part, combine. Sorting works too: sort the chunks in parallel, then merge. Algorithms where each step needs the result of the previous one (a sliding window, most DP loops) are harder. Prefix sums have a well-known two-pass version. In Python remember the global interpreter lock: for CPU-heavy work use processes, or a library that releases the lock, and count the cost of copying data between processes.

Lessons: [Sorting algorithms](07_sorting_algorithms.ipynb), [Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb)
</details>

**Q53. Someone sends your web server 100 000 specially chosen keys and it stops responding. What happened?**

<details><summary>Answer</summary>

**Hash flooding:** the keys all collide, so each dict insertion costs O(n) and the whole request O(n²). The defence is a hash with a secret random seed, so that an attacker can't predict collisions. Python randomises the hashes of `str` and `bytes` per process, and Rust's `HashMap` uses a randomly seeded hash by default. Integer hashes in Python are predictable, which is why some contest sites see "anti-hash" tests. Limit the size of requests as well.

Lessons: [Hashing](03_hashing.ipynb), [String algorithms](24_string_algorithms.ipynb)
</details>

**Q54. When would you write KMP or a rolling hash instead of calling `find`?**

<details><summary>Answer</summary>

For a plain search, never: the library is faster and tested. The algorithms earn their place when the question is about **structure**: the period of a string, the longest border, the longest repeated substring, comparing many windows with each other, many patterns at once, or a stream you can't rewind. For a rolling hash also say how you handle collisions: compare the characters on a match, or use a large prime with a random base and state the small error probability.

Lesson: [String algorithms](24_string_algorithms.ipynb)
</details>

**Q55. (Rust) Why are linked-list and tree problems harder in Rust, and what are your standard moves?**

<details><summary>Answer</summary>

Each node has one owner. In `Option<Box<ListNode>>` you can't keep two mutable pointers into the same list, which is what most list algorithms do. Standard moves: `take()` moves the `next` pointer out and leaves `None`, so you can relink; a cursor of type `&mut Option<Box<ListNode>>` walks to an insertion point; for fast and slow pointers use two **shared** borrows. Trees come as `Option<Rc<RefCell<TreeNode>>>`: clone the `Rc` (cheap) and keep each `borrow()` short, since an overlapping `borrow_mut()` panics at run time. In your own code prefer an **arena**: nodes in a `Vec`, indexes as links.

Lessons: [Linked lists](08_linked_lists.ipynb), Rust track: [Linked lists in Rust](../09-rust/05-data-structures/09_linked_lists_in_rust.md), [Trees in Rust](../09-rust/05-data-structures/10_trees_in_rust.md)
</details>

**Q56. Halfway through coding you realise that your approach is wrong. What do you do?**

<details><summary>Answer</summary>

Say it at once and calmly: "This breaks when two intervals share an end point; let me check." Show the failing example, then decide aloud: can a small change fix it, or is the idea itself wrong? If it is wrong, say which part you can keep, for instance the parsing or the helper function. If time is short, offer the slower correct version first and describe the better one. Interviewers judge how you handle the correction. Silently patching special cases looks much worse than changing direction.

Lesson: [How to practise DSA](00_how_to_practice.md)
</details>

**Q57. The interviewer gives you a hint you don't understand, or suggests something you think is wrong. How do you react?**

<details><summary>Answer</summary>

Treat it as information. Put the hint into your own words and test it on your example: "You mean I should process the numbers from the largest down? Then for 5 I would already know…". If you disagree, bring a concrete input rather than an opinion: "With [1, 3, 4] and 6 that would give three coins; is that what you had in mind?" Either you find your mistake, or you show that you can check a claim politely. Ignoring the hint is the only bad answer.

Lesson: [How to practise DSA](00_how_to_practice.md)
</details>

---

## Where to practise

- The [problem tracker](problems.md) lists every LeetCode problem of this track by pattern. Pick one at random and name the pattern before you open it.
- [Tech Interview Handbook — Coding interview techniques](https://www.techinterviewhandbook.org/coding-interview-techniques/) — ways to get unstuck, with examples.
- [NeetCode roadmap](https://neetcode.io/roadmap) — the same patterns with video explanations.
- [Pramp](https://www.pramp.com/) — free practice interviews with other learners; explaining aloud to a stranger is the part you can't train alone.
