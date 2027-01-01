# 08 · Data structures and algorithms

> **Status: complete (2026-12-26).** All 25 lessons, the interview bank (57 questions) and the problem tracker (296 LeetCode problems) are written and checked; every notebook follows the [lesson format](../README.md#how-lessons-work), runs offline in seconds and links to the next one. Each pattern also exists as a tested Rust module.

Data structures and algorithms as a small set of reusable **patterns**. Each lesson has a visual walkthrough, a Python template worth memorising, worked problems with tests, a graded LeetCode practice list, and an "In Rust" box with the same pattern in Rust.

**Prerequisites:** Python basics and data structures ([Python track](../01-python/README.md), sections 01 and 04). For the Rust boxes: [Rust basics](../09-rust/README.md).
**Format:** Jupyter notebooks (lesson 00 is markdown); LeetCode problems are linked, not copied.

**Start here:** [How to practise](00_how_to_practice.md), then the lessons in order. Solve three to five problems from the practice list after each lesson and tick them in the [tracker](problems.md).

## Map of the track

```mermaid
flowchart TD
    A["Foundations: how to practise, complexity"] --> B["Arrays and scans: prefix sums, hashing, two pointers, sliding window, binary search, sorting"]
    B --> C["Linear structures: linked lists, stacks, queues, monotonic structures"]
    C --> D["Recursion and trees: backtracking, trees, BSTs, heaps, tries"]
    D --> E["Graphs: BFS and DFS, topological sort, union–find, shortest paths"]
    D --> F["Optimisation: intervals, greedy, dynamic programming"]
    E --> G["Extras: bits and math, range-query trees, string algorithms"]
    F --> G
```

## Which pattern? Read the problem for these signals

| The problem says… | Think of | Lesson | Try first |
|---|---|---|---|
| "how many", "seen before", "pairs that add up to" | hash map or set | [03 Hashing](03_hashing.ipynb) | [1 Two Sum](https://leetcode.com/problems/two-sum/) |
| "sum of a range", "subarray sum equals k" | prefix sums (plus a hash map) | [02 Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb) | [560 Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/) |
| sorted input, pairs, "in place" | two pointers | [04 Two pointers](04_two_pointers.ipynb) | [167 Two Sum II](https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/) |
| "longest / shortest substring or subarray such that…" | sliding window | [05 Sliding window](05_sliding_window.ipynb) | [3 Longest Substring Without Repeating Characters](https://leetcode.com/problems/longest-substring-without-repeating-characters/) |
| sorted data, "smallest value that works" | binary search, also on the answer | [06 Binary search](06_binary_search.ipynb) | [875 Koko Eating Bananas](https://leetcode.com/problems/koko-eating-bananas/) |
| "in order", "k-th largest" without a stream | sorting, quickselect | [07 Sorting algorithms](07_sorting_algorithms.ipynb) | [912 Sort an Array](https://leetcode.com/problems/sort-an-array/) |
| nodes with `next`, "reverse", "find the cycle" | dummy node, fast and slow pointers | [08 Linked lists](08_linked_lists.ipynb) | [206 Reverse Linked List](https://leetcode.com/problems/reverse-linked-list/) |
| matching brackets, "next greater element" | stack, monotonic stack | [09 Stacks and queues](09_stacks_queues_and_monotonic_structures.ipynb) | [739 Daily Temperatures](https://leetcode.com/problems/daily-temperatures/) |
| "all combinations / permutations / ways to…" | backtracking | [10 Recursion and backtracking](10_recursion_and_backtracking.ipynb) | [78 Subsets](https://leetcode.com/problems/subsets/) |
| a tree: depth, path, level, ancestor | DFS or BFS on the tree | [11 Trees](11_trees_and_traversals.ipynb), [12 BSTs](12_binary_search_trees.ipynb) | [104 Maximum Depth of Binary Tree](https://leetcode.com/problems/maximum-depth-of-binary-tree/) |
| "top k", "k-th", "median of a stream", "merge k" | heap | [13 Heaps](13_heaps_and_priority_queues.ipynb) | [703 Kth Largest Element in a Stream](https://leetcode.com/problems/kth-largest-element-in-a-stream/) |
| a grid or network, "connected", "fewest steps" | BFS or DFS | [14 Graphs](14_graphs_fundamentals.ipynb) | [200 Number of Islands](https://leetcode.com/problems/number-of-islands/) |
| "prerequisites", "before", groups that merge | topological sort, union–find | [15 Topological sort and union–find](15_topological_sort_and_union_find.ipynb) | [207 Course Schedule](https://leetcode.com/problems/course-schedule/) |
| "cheapest / shortest route" with weights | Dijkstra, Bellman–Ford, MST | [16 Shortest paths and MST](16_shortest_paths_and_mst.ipynb) | [743 Network Delay Time](https://leetcode.com/problems/network-delay-time/) |
| "starts with", many words at once | trie | [17 Tries](17_tries.ipynb) | [208 Implement Trie](https://leetcode.com/problems/implement-trie-prefix-tree/) |
| start and end times, "overlap", "rooms" | sort intervals, sweep line | [18 Intervals](18_intervals_and_sweep_line.ipynb) | [56 Merge Intervals](https://leetcode.com/problems/merge-intervals/) |
| "maximum number of…", a local choice looks safe | greedy, with a proof | [19 Greedy](19_greedy_algorithms.ipynb) | [55 Jump Game](https://leetcode.com/problems/jump-game/) |
| "number of ways", "minimum cost", choices that overlap | dynamic programming | [20 DP fundamentals](20_dynamic_programming_fundamentals.ipynb), [21 DP patterns](21_dynamic_programming_patterns.ipynb) | [70 Climbing Stairs](https://leetcode.com/problems/climbing-stairs/) |
| "without extra memory", "appears once", powers of 2 | bit tricks | [22 Bits and math](22_bit_manipulation_and_math.ipynb) | [136 Single Number](https://leetcode.com/problems/single-number/) |
| many range queries mixed with updates | Fenwick or segment tree | [23 Advanced data structures](23_advanced_data_structures.ipynb) | [307 Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/) |
| "repeated substring", pattern search | KMP, rolling hash | [24 String algorithms](24_string_algorithms.ipynb) | [28 Find the Index of the First Occurrence in a String](https://leetcode.com/problems/find-the-index-of-the-first-occurrence-in-a-string/) |

These signals are hints, not rules: check the constraints before you commit to a pattern ([lesson 00, section 2](00_how_to_practice.md)).

## Study plan: 8 weeks at 8–10 hours a week

| Week | Lessons | Problems from the tracker |
|---|---|---|
| 1 | 00–03: method, complexity, arrays, hashing | 12–15, mostly Easy |
| 2 | 04–06: two pointers, sliding window, binary search | 15–18 |
| 3 | 07–09: sorting, linked lists, stacks and queues | 15 |
| 4 | 10–12: backtracking, trees, BSTs | 15–18, and one mixed session a week from now on |
| 5 | 13–15: heaps, graphs, topological sort and union–find | 15 |
| 6 | 16–19: shortest paths, tries, intervals, greedy | 15 |
| 7 | 20–21: dynamic programming | 15–18 |
| 8 | 22, stretch lessons 23–24, mixed review | 10, plus everything due for review |

That adds up to about 120 problems, enough for the 75 problems of the Blind 75 list and a good part of the NeetCode 150. The details, a six-week version and the review schedule are in [lesson 00, sections 6 and 8](00_how_to_practice.md).

**In Rust too:** every lesson has a module of `todo!()` exercises in [`09-rust/code/exercises/src/`](../09-rust/code/exercises/src/). Run `cargo test -p exercises dsa_05` from `09-rust/code` for lesson 05, and compare with the solved copy in `solutions`. The matching data-structure lessons are in [Rust, section 05](../09-rust/05-data-structures/01_complexity_and_dsa_in_rust.md).

**In Go too:** every lesson ends with a section "In Go": the main templates in Go and the typical mistakes. The code is tested, in [`13-go/code/solutions/`](../13-go/code/solutions/). Run `go test ./solutions/dsa_05...` from `13-go/code` for lesson 05. Exercises with stubs and tests are in the matching data-structure lessons, [Go, section 05](../13-go/05-data-structures/01_complexity_and_dsa_in_go.md).

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 00 | [How to practice](00_how_to_practice.md) | Core | markdown | UMPIRE-style approach; brute force → optimise; edge cases; time-boxing; spaced repetition; how to use the tracker | ready |
| 01 | [Complexity analysis](01_complexity_analysis.ipynb) | Core | notebook | Big-O/Θ/Ω; growth plot; loops and recursion trees; amortised analysis; space; Python built-in costs | ready |
| 02 | [Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb) | Core | notebook | in-place techniques; prefix sums and difference arrays (visual); 2-D prefix sums; Kadane | ready |
| 03 | [Hashing](03_hashing.ipynb) | Core | notebook | counting; complements (Two Sum); grouping (anagrams); seen-sets; pitfalls | ready |
| 04 | [Two pointers](04_two_pointers.ipynb) | Core | notebook | opposite ends; fast/slow; partitioning; sorted arrays (pointer-movement visual) | ready |
| 05 | [Sliding window](05_sliding_window.ipynb) | Core | notebook | fixed and variable windows; expand/shrink template; counting inside a window; monotonic deque | ready |
| 06 | [Binary search](06_binary_search.ipynb) | Core | notebook | lower/upper-bound templates; rotated arrays; binary search on the answer (search-space visual); off-by-one checklist | ready |
| 07 | [Sorting algorithms](07_sorting_algorithms.ipynb) | Core | notebook | insertion/selection (why slow); merge sort; quicksort (partition visual); heap sort; counting/radix/bucket; stability; `cmp_to_key`; quickselect | ready |
| 08 | [Linked lists](08_linked_lists.ipynb) | Core | notebook | dummy nodes; reversal (visual); fast/slow pointers; merging; LRU cache (hash map + doubly linked list) | ready |
| 09 | [Stacks queues and monotonic structures](09_stacks_queues_and_monotonic_structures.ipynb) | Core | notebook | bracket matching; expression evaluation; monotonic stack (next-greater visual); monotonic deque | ready |
| 10 | [Recursion and backtracking](10_recursion_and_backtracking.ipynb) | Core | notebook | the call stack (visual); subsets/permutations/combinations templates; pruning; N-Queens; word search; sudoku | ready |
| 11 | [Trees and traversals](11_trees_and_traversals.ipynb) | Core | notebook | DFS pre/in/post (recursive and iterative); BFS levels; height, diameter, balance; path sums; LCA; serialisation (tree visuals) | ready |
| 12 | [Binary search trees](12_binary_search_trees.ipynb) | Core | notebook | search/insert/delete; validation; kth smallest; successor; balanced-tree idea (→ sortedcontainers) | ready |
| 13 | [Heaps and priority queues](13_heaps_and_priority_queues.ipynb) | Core | notebook | top-k; k-way merge; two heaps for a running median (visual); scheduling | ready |
| 14 | [Graphs fundamentals](14_graphs_fundamentals.ipynb) | Core | notebook | adjacency lists/matrices; BFS/DFS order (visual); components; grids (islands, flood fill); bipartite check | ready |
| 15 | [Topological sort and union find](15_topological_sort_and_union_find.ipynb) | Core | notebook | Kahn's algorithm and DFS topo-sort; cycle detection; DSU with path compression and rank (forest visual); weighted DSU | ready |
| 16 | [Shortest paths and MST](16_shortest_paths_and_mst.ipynb) | Core | notebook | Dijkstra (visual); 0-1 BFS; Bellman–Ford; Floyd–Warshall; A* idea; Kruskal/Prim | ready |
| 17 | [Tries](17_tries.ipynb) | Core | notebook | structure (visual); insert/search/prefix; Word Search II; autocomplete (→ system design) | ready |
| 18 | [Intervals and sweep line](18_intervals_and_sweep_line.ipynb) | Core | notebook | merge/insert intervals; meeting rooms with a heap; sweep-line events (timeline visual); skyline | ready |
| 19 | [Greedy algorithms](19_greedy_algorithms.ipynb) | Core | notebook | exchange argument; interval scheduling; jump game; gas station; when greedy fails | ready |
| 20 | [Dynamic programming fundamentals](20_dynamic_programming_fundamentals.ipynb) | Core | notebook | memoisation vs tabulation (DP-table visual); 1-D DP (stairs, robber, coin change, decode ways); state-design checklist | ready |
| 21 | [Dynamic programming patterns](21_dynamic_programming_patterns.ipynb) | Core | notebook | grid DP; 0/1 and unbounded knapsack; LIS in O(n log n); LCS/edit distance (table visual); palindromes; interval DP; tree DP; bitmask intro; state-machine DP (stocks) | ready |
| 22 | [Bit manipulation and math](22_bit_manipulation_and_math.ipynb) | Core | notebook | XOR tricks; masks; counting bits; gcd/lcm; sieve; fast modular exponentiation; reservoir sampling | ready |
| 23 | [Advanced data structures](23_advanced_data_structures.ipynb) | Stretch | notebook | segment tree (range query/update visual); Fenwick tree; sparse table; ordered sets | ready |
| 24 | [String algorithms](24_string_algorithms.ipynb) | Stretch | notebook | KMP prefix function (visual); Z-algorithm; Rabin–Karp rolling hash; Manacher and suffix arrays (pointers only) | ready |

### Advanced and niche

These lessons go beyond what most interviews ask. Read them when the core lessons are easy for you, or when a topic makes you curious. They are in Python and Rust.

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 25 | [Design a data structure](25_design_a_data_structure.ipynb) | Core | notebook | LFU cache; All O(1); snapshot array; max-frequency stack; hit counter | ready |
| 26 | [AVL trees](26_avl_trees.ipynb) | Stretch | notebook | rotations; insert and delete; rank and k-th smallest; measured heights | ready |
| 27 | [Red–black trees and treaps](27_red_black_trees_and_treaps.ipynb) | Stretch | notebook | colour rules; insert and delete; 2-3-4 trees; split and merge | ready |
| 28 | [B-trees and skip lists](28_b_trees_and_skip_lists.ipynb) | Stretch | notebook | splitting nodes; B+ trees and range scans; page size and height; skip list | ready |
| 29 | [Segment tree variants](29_segment_tree_variants.ipynb) | Stretch | notebook | trees that grow on demand; compressed coordinates; interval tree; persistent versions; 2-D Fenwick | ready |
| 30 | [Square-root decomposition and Mo's algorithm](30_sqrt_decomposition_and_mos_algorithm.ipynb) | Stretch | notebook | blocks; Mo's order; offline queries | ready |
| 31 | [Advanced tries](31_advanced_tries.ipynb) | Stretch | notebook | radix trie; binary trie; Huffman codes; Aho–Corasick | ready |
| 32 | [Suffix arrays and palindromes](32_suffix_arrays_and_palindromes.ipynb) | Stretch | notebook | suffix array; LCP; suffix automaton; Manacher | ready |
| 33 | [Graph connectivity](33_graph_connectivity.ipynb) | Core | notebook | strongly connected components; bridges; articulation points; Euler paths; 2-SAT | ready |
| 34 | [Queries on trees](34_queries_on_trees.ipynb) | Stretch | notebook | binary lifting; Euler tour; re-rooting; heavy-light and centroid decomposition | ready |
| 35 | [Max flow and matching](35_max_flow_and_matching.ipynb) | Stretch | notebook | residual graph; Edmonds–Karp; Dinic; min cut; bipartite matching | ready |
| 36 | [Digit and bitmask DP](36_digit_and_bitmask_dp.ipynb) | Core | notebook | counting numbers digit by digit; subsets; travelling salesman; broken profile | ready |
| 37 | [DP optimisations](37_dp_optimisations.ipynb) | Stretch | notebook | monotonic queue; convex hull trick; divide and conquer; Knuth; matrix powers | ready |
| 38 | Number theory and counting | Stretch | notebook | extended Euclid; modular inverse; nCr modulo p; inclusion–exclusion; Catalan numbers | planned |
| 39 | [Game theory](39_game_theory.ipynb) | Stretch | notebook | win and lose positions; minimax; alpha–beta; Nim; Grundy numbers | ready |
| 40 | Geometry and spatial structures | Stretch | notebook | cross product; convex hull; closest pair; k-d tree; quadtree | planned |
| 41 | [Probabilistic data structures](41_probabilistic_data_structures.ipynb) | Stretch | notebook | Bloom and cuckoo filter; Count-Min sketch; HyperLogLog; MinHash | ready |

## Track files

- [`interview.md`](interview.md) — 57 interview questions (basic → intermediate → advanced): choosing a structure, defending a complexity, follow-ups such as "what if it doesn't fit in memory?", and behaviour in the interview; collapsible answers, each linked to its lesson
- [`problems.md`](problems.md) — tracker with 296 LeetCode problems by lesson, with difficulty, pattern and list membership (all of NeetCode 150, Blind 75 and Grind 75) and a tick box each

## Sources and further study

All links were checked online in December 2026.

- [NeetCode roadmap](https://neetcode.io/roadmap)
- [Grind 75](https://www.techinterviewhandbook.org/grind75/)
- [Tech Interview Handbook](https://www.techinterviewhandbook.org/)
- [LeetCode 75](https://leetcode.com/studyplan/leetcode-75/)
- [LeetCode Top Interview 150](https://leetcode.com/studyplan/top-interview-150/)
- [CP-Algorithms](https://cp-algorithms.com/)
- [VisuAlgo](https://visualgo.net/)
