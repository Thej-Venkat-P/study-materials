<!-- kb_id: dsa-root | version: 6.0 -->
# 07 — Data Structures & Algorithms

**Audience:** interview-ready DSA (beginner → advanced structures)  
**Main medium:** `lessons/<module>/lesson.ipynb`  
**Status:** Top-level subject (promoted from Core CS)

## How this curriculum was designed

Ordering follows:

- [Scaler DSA syllabus](https://www.scaler.com/blog/data-structure-syllabus/) — complexity → linear → trees → graphs → DP  
- Advanced interview staples: **Trie, Segment Tree, Fenwick, DSU (incl. weighted), KMP, Dijkstra**  
- Each module includes a **named LeetCode walkthrough** with full Python

## Curriculum map

| # | Module | Focus | LC anchor | Est. |
|---|--------|-------|-----------|------|
| 01 | [complexity](lessons/01_complexity_big_o/) | Big-O, amortized | 70 | 60–90m |
| 02 | [arrays / two pointers](lessons/02_arrays_two_pointers/) | prefixes, 3Sum | 15 | 75–90m |
| 03 | [strings / KMP](lessons/03_strings_kmp/) | π / LPS | 28 | 90–120m |
| 04 | [hashing / window](lessons/04_hashing_sliding_window/) | dict windows | 3 | 75–90m |
| 05 | [linked lists](lessons/05_linked_lists/) | reverse, Floyd | 206/141 | 75–90m |
| 06 | [stacks / queues](lessons/06_stacks_queues/) | monotonic stack | 739 | 75–90m |
| 07 | [trees / BST](lessons/07_binary_trees_bst/) | traversals, LCA | 104/98/236 | 90–120m |
| 08 | [heaps / heapq](lessons/08_heaps_heapq/) | Top-K | 215 | 75–90m |
| 09 | [sorted structures](lessons/09_sorted_structures/) | bisect, ZSET idea | 480 sketch | 75–90m |
| 10 | [trie](lessons/10_trie/) | prefix tree | 208 | 75–90m |
| 11 | [segment tree / Fenwick](lessons/11_segment_tree_fenwick/) | range queries | 307 | 90–120m |
| 12 | [DSU](lessons/12_union_find_dsu/) | union-find, weighted | 547 | 90–120m |
| 13 | [graphs BFS/DFS](lessons/13_graphs_bfs_dfs/) | islands, topo | 200/207 | 90–120m |
| 14 | [shortest paths](lessons/14_shortest_paths/) | Dijkstra | 743 | 90–120m |
| 15 | [sort / binary search](lessons/15_sorting_binary_search/) | search on answer | 875 | 75–90m |
| 16 | [recursion / greedy / DP](lessons/16_recursion_greedy_dp/) | coin change, LIS | 322/300 | 120–150m |

**Total:** roughly **20–30 hours** focused study.

Interview bank: [`interview/questions.md`](interview/questions.md)

## Outcomes

1. Implement and complexity-analyze core structures in Python  
2. Explain KMP, Dijkstra, DSU, Trie, Segment Tree in an interview  
3. Pattern-match LeetCode mediums to the right tool  
