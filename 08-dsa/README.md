# 08 · Data structures and algorithms

> **Status: being rebuilt.** Lessons marked *planned* aren't written yet. Progress is tracked in the [root README](../README.md), and every lesson follows the [lesson format](../README.md#how-lessons-work).

DSA as reusable patterns: each lesson has a visual walkthrough, a Python template, worked problems with tests, and a graded LeetCode practice list.

**Prerequisites:** [Python basics](../01-python/README.md) and [Python data structures](../01-python/README.md).
**Format:** Jupyter notebooks; LeetCode problems are linked, not copied.

## Curriculum

| # | Lesson | Level | Format | Topics | Status |
|---|---|---|---|---|---|
| 00 | How to practice | Core | markdown | UMPIRE-style approach; brute force → optimise; edge cases; time-boxing; spaced repetition; how to use the tracker | planned |
| 01 | Complexity analysis | Core | notebook | Big-O/Θ/Ω; growth plot; loops and recursion trees; amortised analysis; space; Python built-in costs | planned |
| 02 | Arrays and prefix sums | Core | notebook | in-place techniques; prefix sums and difference arrays (visual); 2-D prefix sums; Kadane | planned |
| 03 | Hashing | Core | notebook | counting; complements (Two Sum); grouping (anagrams); seen-sets; pitfalls | planned |
| 04 | Two pointers | Core | notebook | opposite ends; fast/slow; partitioning; sorted arrays (pointer-movement visual) | planned |
| 05 | [Sliding window](05_sliding_window.ipynb) | Core | notebook | fixed and variable windows; expand/shrink template; counting inside a window; monotonic deque | ready |
| 06 | Binary search | Core | notebook | lower/upper-bound templates; rotated arrays; binary search on the answer (search-space visual); off-by-one checklist | planned |
| 07 | Sorting algorithms | Core | notebook | insertion/selection (why slow); merge sort; quicksort (partition visual); heap sort; counting/radix/bucket; stability; `cmp_to_key`; quickselect | planned |
| 08 | Linked lists | Core | notebook | dummy nodes; reversal (visual); fast/slow pointers; merging; LRU cache (hash map + doubly linked list) | planned |
| 09 | Stacks queues and monotonic structures | Core | notebook | bracket matching; expression evaluation; monotonic stack (next-greater visual); monotonic deque | planned |
| 10 | Recursion and backtracking | Core | notebook | the call stack (visual); subsets/permutations/combinations templates; pruning; N-Queens; word search; sudoku | planned |
| 11 | Trees and traversals | Core | notebook | DFS pre/in/post (recursive and iterative); BFS levels; height, diameter, balance; path sums; LCA; serialisation (tree visuals) | planned |
| 12 | Binary search trees | Core | notebook | search/insert/delete; validation; kth smallest; successor; balanced-tree idea (→ sortedcontainers) | planned |
| 13 | Heaps and priority queues | Core | notebook | top-k; k-way merge; two heaps for a running median (visual); scheduling | planned |
| 14 | Graphs fundamentals | Core | notebook | adjacency lists/matrices; BFS/DFS order (visual); components; grids (islands, flood fill); bipartite check | planned |
| 15 | Topological sort and union find | Core | notebook | Kahn's algorithm and DFS topo-sort; cycle detection; DSU with path compression and rank (forest visual); weighted DSU | planned |
| 16 | Shortest paths and MST | Core | notebook | Dijkstra (visual); 0-1 BFS; Bellman–Ford; Floyd–Warshall; A* idea; Kruskal/Prim | planned |
| 17 | Tries | Core | notebook | structure (visual); insert/search/prefix; Word Search II; autocomplete (→ system design) | planned |
| 18 | Intervals and sweep line | Core | notebook | merge/insert intervals; meeting rooms with a heap; sweep-line events (timeline visual); skyline | planned |
| 19 | Greedy algorithms | Core | notebook | exchange argument; interval scheduling; jump game; gas station; when greedy fails | planned |
| 20 | Dynamic programming fundamentals | Core | notebook | memoisation vs tabulation (DP-table visual); 1-D DP (stairs, robber, coin change, decode ways); state-design checklist | planned |
| 21 | Dynamic programming patterns | Core | notebook | grid DP; 0/1 and unbounded knapsack; LIS in O(n log n); LCS/edit distance (table visual); palindromes; interval DP; tree DP; bitmask intro; state-machine DP (stocks) | planned |
| 22 | Bit manipulation and math | Core | notebook | XOR tricks; masks; counting bits; gcd/lcm; sieve; fast modular exponentiation; reservoir sampling | planned |
| 23 | Advanced data structures | Stretch | notebook | segment tree (range query/update visual); Fenwick tree; sparse table; ordered sets | planned |
| 24 | String algorithms | Stretch | notebook | KMP prefix function (visual); Z-algorithm; Rabin–Karp rolling hash; Manacher and suffix arrays (pointers only) | planned |

## Track files

- `interview.md` — interview questions with collapsible answers *(planned)*
- [`problems.md`](problems.md) — LeetCode tracker by pattern and difficulty (grows with each lesson; ~200 problems when complete)

## Sources and further study

Links are checked online before the track is marked complete.

- [NeetCode roadmap](https://neetcode.io/roadmap)
- [Grind 75](https://www.techinterviewhandbook.org/grind75/)
- [Tech Interview Handbook](https://www.techinterviewhandbook.org/)
- [LeetCode 75](https://leetcode.com/studyplan/leetcode-75/)
- [LeetCode Top Interview 150](https://leetcode.com/studyplan/top-interview-150/)
- [CP-Algorithms](https://cp-algorithms.com/)
- [VisuAlgo](https://visualgo.net/)
