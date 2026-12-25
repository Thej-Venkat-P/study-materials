# LeetCode problem tracker

updated: 2026-12-26 · 296 problems, grouped by the lesson that teaches their pattern, easy → hard. Every problem of the NeetCode 150, Blind 75 and Grind 75 lists is here exactly once, plus extras that practise something the lists miss.

**How to use it:** tick a box when you've solved a problem **without** looking at a solution, and come back to it a few days later ([how to practise](00_how_to_practice.md) has a review schedule). If you'd rather keep your progress out of git, copy this file to `problems.private.md` — files with `.private.` in the name are never committed.

**Columns:** **NC150** = NeetCode 150, **B75** = Blind 75, **G75** = Grind 75 (the site's default 8-week schedule). Difficulty is LeetCode's own label. List membership was checked against the lists' own data in December 2026.

**Short on time?** Do the B75 rows first, then the remaining G75 rows, then NC150.

| # | Lesson | Problems | Easy | Medium | Hard | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|---|
| 01 | [Complexity analysis](01_complexity_analysis.ipynb) | 4 | 4 |  |  |  |  |  |
| 02 | [Arrays and prefix sums](02_arrays_and_prefix_sums.ipynb) | 11 | 2 | 8 | 1 | 2 | 2 | 2 |
| 03 | [Hashing](03_hashing.ipynb) | 13 | 8 | 5 |  | 7 | 6 | 6 |
| 04 | [Two pointers](04_two_pointers.ipynb) | 12 | 6 | 5 | 1 | 5 | 3 | 5 |
| 05 | [Sliding window](05_sliding_window.ipynb) | 15 | 3 | 9 | 3 | 6 | 4 | 4 |
| 06 | [Binary search](06_binary_search.ipynb) | 15 | 5 | 8 | 2 | 7 | 2 | 4 |
| 07 | [Sorting algorithms](07_sorting_algorithms.ipynb) | 9 | 2 | 5 | 2 |  |  |  |
| 08 | [Linked lists](08_linked_lists.ipynb) | 16 | 6 | 8 | 2 | 11 | 6 | 6 |
| 09 | [Stacks, queues and monotonic structures](09_stacks_queues_and_monotonic_structures.ipynb) | 16 | 4 | 9 | 3 | 7 | 1 | 6 |
| 10 | [Recursion and backtracking](10_recursion_and_backtracking.ipynb) | 13 |  | 10 | 3 | 9 | 2 | 5 |
| 11 | [Trees and traversals](11_trees_and_traversals.ipynb) | 15 | 7 | 6 | 2 | 12 | 8 | 9 |
| 12 | [Binary search trees](12_binary_search_trees.ipynb) | 11 | 2 | 8 | 1 | 3 | 3 | 3 |
| 13 | [Heaps and priority queues](13_heaps_and_priority_queues.ipynb) | 12 | 2 | 8 | 2 | 7 | 1 | 3 |
| 14 | [Graphs fundamentals](14_graphs_fundamentals.ipynb) | 14 | 2 | 11 | 1 | 8 | 3 | 6 |
| 15 | [Topological sort and union–find](15_topological_sort_and_union_find.ipynb) | 14 | 2 | 10 | 2 | 7 | 4 | 3 |
| 16 | [Shortest paths and MST](16_shortest_paths_and_mst.ipynb) | 10 |  | 7 | 3 | 4 |  |  |
| 17 | [Tries](17_tries.ipynb) | 8 |  | 7 | 1 | 3 | 3 | 1 |
| 18 | [Intervals and sweep line](18_intervals_and_sweep_line.ipynb) | 11 | 1 | 8 | 2 | 6 | 5 | 2 |
| 19 | [Greedy algorithms](19_greedy_algorithms.ipynb) | 12 | 1 | 10 | 1 | 8 | 2 | 1 |
| 20 | [Dynamic programming fundamentals](20_dynamic_programming_fundamentals.ipynb) | 13 | 2 | 10 | 1 | 8 | 7 | 3 |
| 21 | [Dynamic programming patterns](21_dynamic_programming_patterns.ipynb) | 20 |  | 15 | 5 | 15 | 5 | 4 |
| 22 | [Bit manipulation and math](22_bit_manipulation_and_math.ipynb) | 21 | 9 | 12 |  | 15 | 8 | 2 |
| 23 | [Advanced data structures](23_advanced_data_structures.ipynb) | 5 |  | 2 | 3 |  |  |  |
| 24 | [String algorithms](24_string_algorithms.ipynb) | 6 | 2 | 1 | 3 |  |  |  |
| | **Total** | **296** | **70** | **182** | **44** | **150** | **75** | **75** |

## 01 · Complexity analysis — [lesson](01_complexity_analysis.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 509 | [Fibonacci Number](https://leetcode.com/problems/fibonacci-number/) | Easy | recursion tree → loop | | | |
| [ ] | 1342 | [Number of Steps to Reduce a Number to Zero](https://leetcode.com/problems/number-of-steps-to-reduce-a-number-to-zero/) | Easy | halving: O(log n) | | | |
| [ ] | 1512 | [Number of Good Pairs](https://leetcode.com/problems/number-of-good-pairs/) | Easy | pairs O(n²) → counting O(n) | | | |
| [ ] | 1929 | [Concatenation of Array](https://leetcode.com/problems/concatenation-of-array/) | Easy | amortised append | | | |

## 02 · Arrays and prefix sums — [lesson](02_arrays_and_prefix_sums.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 303 | [Range Sum Query - Immutable](https://leetcode.com/problems/range-sum-query-immutable/) | Easy | prefix sums | | | |
| [ ] | 724 | [Find Pivot Index](https://leetcode.com/problems/find-pivot-index/) | Easy | prefix sums | | | |
| [ ] | 238 | [Product of Array Except Self](https://leetcode.com/problems/product-of-array-except-self/) | Medium | prefix/suffix products | ✓ | ✓ | ✓ |
| [ ] | 189 | [Rotate Array](https://leetcode.com/problems/rotate-array/) | Medium | in place (reversal) | | | |
| [ ] | 271 | [Encode and Decode Strings](https://leetcode.com/problems/encode-and-decode-strings/) (Premium; free on [NeetCode](https://neetcode.io/problems/string-encode-and-decode)) | Medium | string scan (length prefix) | ✓ | ✓ | |
| [ ] | 8 | [String to Integer (atoi)](https://leetcode.com/problems/string-to-integer-atoi/) | Medium | string scan | | | ✓ |
| [ ] | 560 | [Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/) | Medium | prefix sums + hash map | | | |
| [ ] | 525 | [Contiguous Array](https://leetcode.com/problems/contiguous-array/) | Medium | prefix sums + hash map (first index) | | | |
| [ ] | 1109 | [Corporate Flight Bookings](https://leetcode.com/problems/corporate-flight-bookings/) | Medium | difference array | | | |
| [ ] | 304 | [Range Sum Query 2D - Immutable](https://leetcode.com/problems/range-sum-query-2d-immutable/) | Medium | 2-D prefix sums | | | |
| [ ] | 41 | [First Missing Positive](https://leetcode.com/problems/first-missing-positive/) | Hard | in place (array as hash table) | | | |

## 03 · Hashing — [lesson](03_hashing.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 217 | [Contains Duplicate](https://leetcode.com/problems/contains-duplicate/) | Easy | seen-set | ✓ | ✓ | ✓ |
| [ ] | 242 | [Valid Anagram](https://leetcode.com/problems/valid-anagram/) | Easy | counting | ✓ | ✓ | ✓ |
| [ ] | 1 | [Two Sum](https://leetcode.com/problems/two-sum/) | Easy | complements | ✓ | ✓ | ✓ |
| [ ] | 383 | [Ransom Note](https://leetcode.com/problems/ransom-note/) | Easy | counting | | | ✓ |
| [ ] | 409 | [Longest Palindrome](https://leetcode.com/problems/longest-palindrome/) | Easy | counting (pairs) | | | ✓ |
| [ ] | 169 | [Majority Element](https://leetcode.com/problems/majority-element/) | Easy | counting / Boyer–Moore | | | ✓ |
| [ ] | 205 | [Isomorphic Strings](https://leetcode.com/problems/isomorphic-strings/) | Easy | two maps | | | |
| [ ] | 706 | [Design HashMap](https://leetcode.com/problems/design-hashmap/) | Easy | hash-table design | | | |
| [ ] | 49 | [Group Anagrams](https://leetcode.com/problems/group-anagrams/) | Medium | grouping key | ✓ | ✓ | |
| [ ] | 347 | [Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/) | Medium | counting + bucket sort | ✓ | ✓ | |
| [ ] | 128 | [Longest Consecutive Sequence](https://leetcode.com/problems/longest-consecutive-sequence/) | Medium | seen-set (run starts) | ✓ | ✓ | |
| [ ] | 36 | [Valid Sudoku](https://leetcode.com/problems/valid-sudoku/) | Medium | seen-set with tuple keys | ✓ | | |
| [ ] | 380 | [Insert Delete GetRandom O(1)](https://leetcode.com/problems/insert-delete-getrandom-o1/) | Medium | dict + array | | | |

## 04 · Two pointers — [lesson](04_two_pointers.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 125 | [Valid Palindrome](https://leetcode.com/problems/valid-palindrome/) | Easy | opposite ends | ✓ | ✓ | ✓ |
| [ ] | 26 | [Remove Duplicates from Sorted Array](https://leetcode.com/problems/remove-duplicates-from-sorted-array/) | Easy | read/write | | | |
| [ ] | 283 | [Move Zeroes](https://leetcode.com/problems/move-zeroes/) | Easy | read/write | | | |
| [ ] | 88 | [Merge Sorted Array](https://leetcode.com/problems/merge-sorted-array/) | Easy | merge from the back | | | |
| [ ] | 977 | [Squares of a Sorted Array](https://leetcode.com/problems/squares-of-a-sorted-array/) | Easy | opposite ends, fill from the back | | | |
| [ ] | 680 | [Valid Palindrome II](https://leetcode.com/problems/valid-palindrome-ii/) | Easy | opposite ends + one deletion | | | |
| [ ] | 167 | [Two Sum II - Input Array Is Sorted](https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/) | Medium | opposite ends | ✓ | | |
| [ ] | 15 | [3Sum](https://leetcode.com/problems/3sum/) | Medium | sort + opposite ends | ✓ | ✓ | ✓ |
| [ ] | 11 | [Container With Most Water](https://leetcode.com/problems/container-with-most-water/) | Medium | opposite ends (greedy) | ✓ | ✓ | ✓ |
| [ ] | 75 | [Sort Colors](https://leetcode.com/problems/sort-colors/) | Medium | partition (Dutch flag) | | | ✓ |
| [ ] | 881 | [Boats to Save People](https://leetcode.com/problems/boats-to-save-people/) | Medium | sort + opposite ends | | | |
| [ ] | 42 | [Trapping Rain Water](https://leetcode.com/problems/trapping-rain-water/) | Hard | opposite ends + running maxima | ✓ | | ✓ |

## 05 · Sliding window — [lesson](05_sliding_window.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 643 | [Maximum Average Subarray I](https://leetcode.com/problems/maximum-average-subarray-i/) | Easy | fixed window | | | |
| [ ] | 121 | [Best Time to Buy and Sell Stock](https://leetcode.com/problems/best-time-to-buy-and-sell-stock/) | Easy | running minimum | ✓ | ✓ | ✓ |
| [ ] | 219 | [Contains Duplicate II](https://leetcode.com/problems/contains-duplicate-ii/) | Easy | fixed window + set | | | |
| [ ] | 1456 | [Maximum Number of Vowels in a Substring of Given Length](https://leetcode.com/problems/maximum-number-of-vowels-in-a-substring-of-given-length/) | Medium | fixed window + count | | | |
| [ ] | 3 | [Longest Substring Without Repeating Characters](https://leetcode.com/problems/longest-substring-without-repeating-characters/) | Medium | variable window + set | ✓ | ✓ | ✓ |
| [ ] | 1004 | [Max Consecutive Ones III](https://leetcode.com/problems/max-consecutive-ones-iii/) | Medium | variable window | | | |
| [ ] | 1493 | [Longest Subarray of 1's After Deleting One Element](https://leetcode.com/problems/longest-subarray-of-1s-after-deleting-one-element/) | Medium | variable window | | | |
| [ ] | 904 | [Fruit Into Baskets](https://leetcode.com/problems/fruit-into-baskets/) | Medium | at most k distinct | | | |
| [ ] | 424 | [Longest Repeating Character Replacement](https://leetcode.com/problems/longest-repeating-character-replacement/) | Medium | variable window + count | ✓ | ✓ | |
| [ ] | 209 | [Minimum Size Subarray Sum](https://leetcode.com/problems/minimum-size-subarray-sum/) | Medium | shortest valid window | | | |
| [ ] | 567 | [Permutation in String](https://leetcode.com/problems/permutation-in-string/) | Medium | fixed window + count | ✓ | | |
| [ ] | 438 | [Find All Anagrams in a String](https://leetcode.com/problems/find-all-anagrams-in-a-string/) | Medium | fixed window + count | | | ✓ |
| [ ] | 76 | [Minimum Window Substring](https://leetcode.com/problems/minimum-window-substring/) | Hard | shortest valid window + count | ✓ | ✓ | ✓ |
| [ ] | 239 | [Sliding Window Maximum](https://leetcode.com/problems/sliding-window-maximum/) | Hard | monotonic deque | ✓ | | |
| [ ] | 480 | [Sliding Window Median](https://leetcode.com/problems/sliding-window-median/) | Hard | two heaps / SortedList | | | |

**Not a sliding window (for contrast):** [Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/) (Medium) — negative numbers break the window; use prefix sums + a hash map.

## 06 · Binary search — [lesson](06_binary_search.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 704 | [Binary Search](https://leetcode.com/problems/binary-search/) | Easy | classic closed interval | ✓ |  | ✓ |
| [ ] | 35 | [Search Insert Position](https://leetcode.com/problems/search-insert-position/) | Easy | lower bound |  |  |  |
| [ ] | 278 | [First Bad Version](https://leetcode.com/problems/first-bad-version/) | Easy | first true |  |  | ✓ |
| [ ] | 374 | [Guess Number Higher or Lower](https://leetcode.com/problems/guess-number-higher-or-lower/) | Easy | classic closed interval |  |  |  |
| [ ] | 69 | [Sqrt(x)](https://leetcode.com/problems/sqrtx/) | Easy | last true on the answer |  |  |  |
| [ ] | 74 | [Search a 2D Matrix](https://leetcode.com/problems/search-a-2d-matrix/) | Medium | classic on a flat index | ✓ |  |  |
| [ ] | 34 | [Find First and Last Position of Element in Sorted Array](https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/) | Medium | lower + upper bound |  |  |  |
| [ ] | 153 | [Find Minimum in Rotated Sorted Array](https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/) | Medium | rotation point (first true) | ✓ | ✓ |  |
| [ ] | 33 | [Search in Rotated Sorted Array](https://leetcode.com/problems/search-in-rotated-sorted-array/) | Medium | which half is sorted | ✓ | ✓ | ✓ |
| [ ] | 162 | [Find Peak Element](https://leetcode.com/problems/find-peak-element/) | Medium | first true on the slope |  |  |  |
| [ ] | 875 | [Koko Eating Bananas](https://leetcode.com/problems/koko-eating-bananas/) | Medium | binary search on the answer | ✓ |  |  |
| [ ] | 1011 | [Capacity To Ship Packages Within D Days](https://leetcode.com/problems/capacity-to-ship-packages-within-d-days/) | Medium | binary search on the answer |  |  |  |
| [ ] | 981 | [Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/) | Medium | bisect in a dict of lists | ✓ |  | ✓ |
| [ ] | 4 | [Median of Two Sorted Arrays](https://leetcode.com/problems/median-of-two-sorted-arrays/) | Hard | binary search on the split | ✓ |  |  |
| [ ] | 410 | [Split Array Largest Sum](https://leetcode.com/problems/split-array-largest-sum/) | Hard | binary search on the answer |  |  |  |

## 07 · Sorting algorithms — [lesson](07_sorting_algorithms.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 1122 | [Relative Sort Array](https://leetcode.com/problems/relative-sort-array/) | Easy | counting sort |  |  |  |
| [ ] | 1636 | [Sort Array by Increasing Frequency](https://leetcode.com/problems/sort-array-by-increasing-frequency/) | Easy | tuple key |  |  |  |
| [ ] | 912 | [Sort an Array](https://leetcode.com/problems/sort-an-array/) | Medium | merge sort / heap sort |  |  |  |
| [ ] | 179 | [Largest Number](https://leetcode.com/problems/largest-number/) | Medium | cmp_to_key comparator |  |  |  |
| [ ] | 274 | [H-Index](https://leetcode.com/problems/h-index/) | Medium | sort or counting |  |  |  |
| [ ] | 791 | [Custom Sort String](https://leetcode.com/problems/custom-sort-string/) | Medium | key = rank |  |  |  |
| [ ] | 164 | [Maximum Gap](https://leetcode.com/problems/maximum-gap/) | Medium | buckets (pigeonhole) |  |  |  |
| [ ] | 493 | [Reverse Pairs](https://leetcode.com/problems/reverse-pairs/) | Hard | merge sort + counting |  |  |  |
| [ ] | 315 | [Count of Smaller Numbers After Self](https://leetcode.com/problems/count-of-smaller-numbers-after-self/) | Hard | merge sort with indexes |  |  |  |

Also practised in lesson 07 but tracked elsewhere: Valid Anagram (lesson 03), Sort Colors (lesson 04), Kth Largest Element in an Array (lesson 13), Sort List (lesson 08), Merge Intervals (lesson 18).

## 08 · Linked lists — [lesson](08_linked_lists.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 206 | [Reverse Linked List](https://leetcode.com/problems/reverse-linked-list/) | Easy | in-place reversal | ✓ | ✓ | ✓ |
| [ ] | 21 | [Merge Two Sorted Lists](https://leetcode.com/problems/merge-two-sorted-lists/) | Easy | dummy node + merge | ✓ | ✓ | ✓ |
| [ ] | 141 | [Linked List Cycle](https://leetcode.com/problems/linked-list-cycle/) | Easy | fast and slow (Floyd) | ✓ | ✓ | ✓ |
| [ ] | 876 | [Middle of the Linked List](https://leetcode.com/problems/middle-of-the-linked-list/) | Easy | fast and slow |  |  | ✓ |
| [ ] | 203 | [Remove Linked List Elements](https://leetcode.com/problems/remove-linked-list-elements/) | Easy | dummy node |  |  |  |
| [ ] | 234 | [Palindrome Linked List](https://leetcode.com/problems/palindrome-linked-list/) | Easy | middle + reversal |  |  |  |
| [ ] | 19 | [Remove Nth Node From End of List](https://leetcode.com/problems/remove-nth-node-from-end-of-list/) | Medium | dummy + gap pointers | ✓ | ✓ |  |
| [ ] | 143 | [Reorder List](https://leetcode.com/problems/reorder-list/) | Medium | middle + reversal + weave | ✓ | ✓ |  |
| [ ] | 2 | [Add Two Numbers](https://leetcode.com/problems/add-two-numbers/) | Medium | dummy + carry | ✓ |  |  |
| [ ] | 138 | [Copy List with Random Pointer](https://leetcode.com/problems/copy-list-with-random-pointer/) | Medium | hash map old → new | ✓ |  |  |
| [ ] | 287 | [Find the Duplicate Number](https://leetcode.com/problems/find-the-duplicate-number/) | Medium | Floyd on array indexes | ✓ |  |  |
| [ ] | 142 | [Linked List Cycle II](https://leetcode.com/problems/linked-list-cycle-ii/) | Medium | Floyd: cycle start |  |  |  |
| [ ] | 148 | [Sort List](https://leetcode.com/problems/sort-list/) | Medium | merge sort on a list |  |  |  |
| [ ] | 146 | [LRU Cache](https://leetcode.com/problems/lru-cache/) | Medium | hash map + doubly linked list | ✓ |  | ✓ |
| [ ] | 23 | [Merge k Sorted Lists](https://leetcode.com/problems/merge-k-sorted-lists/) | Hard | merge + heap | ✓ | ✓ | ✓ |
| [ ] | 25 | [Reverse Nodes in k-Group](https://leetcode.com/problems/reverse-nodes-in-k-group/) | Hard | dummy + reversal | ✓ |  |  |

## 09 · Stacks, queues and monotonic structures — [lesson](09_stacks_queues_and_monotonic_structures.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 20 | [Valid Parentheses](https://leetcode.com/problems/valid-parentheses/) | Easy | stack of openers | ✓ | ✓ | ✓ |
| [ ] | 232 | [Implement Queue using Stacks](https://leetcode.com/problems/implement-queue-using-stacks/) | Easy | two stacks (amortised) |  |  | ✓ |
| [ ] | 844 | [Backspace String Compare](https://leetcode.com/problems/backspace-string-compare/) | Easy | stack |  |  |  |
| [ ] | 496 | [Next Greater Element I](https://leetcode.com/problems/next-greater-element-i/) | Easy | monotonic stack + hash map |  |  |  |
| [ ] | 155 | [Min Stack](https://leetcode.com/problems/min-stack/) | Medium | stack of (value, min) | ✓ |  | ✓ |
| [ ] | 150 | [Evaluate Reverse Polish Notation](https://leetcode.com/problems/evaluate-reverse-polish-notation/) | Medium | expression stack | ✓ |  | ✓ |
| [ ] | 22 | [Generate Parentheses](https://leetcode.com/problems/generate-parentheses/) | Medium | explicit stack / backtracking | ✓ |  |  |
| [ ] | 739 | [Daily Temperatures](https://leetcode.com/problems/daily-temperatures/) | Medium | monotonic stack | ✓ |  |  |
| [ ] | 853 | [Car Fleet](https://leetcode.com/problems/car-fleet/) | Medium | sort + monotonic stack | ✓ |  |  |
| [ ] | 394 | [Decode String](https://leetcode.com/problems/decode-string/) | Medium | stack of saved context |  |  |  |
| [ ] | 735 | [Asteroid Collision](https://leetcode.com/problems/asteroid-collision/) | Medium | stack |  |  |  |
| [ ] | 901 | [Online Stock Span](https://leetcode.com/problems/online-stock-span/) | Medium | monotonic stack |  |  |  |
| [ ] | 227 | [Basic Calculator II](https://leetcode.com/problems/basic-calculator-ii/) | Medium | stack of terms |  |  |  |
| [ ] | 84 | [Largest Rectangle in Histogram](https://leetcode.com/problems/largest-rectangle-in-histogram/) | Hard | monotonic stack | ✓ |  | ✓ |
| [ ] | 224 | [Basic Calculator](https://leetcode.com/problems/basic-calculator/) | Hard | saved (result, sign) stack |  |  | ✓ |
| [ ] | 85 | [Maximal Rectangle](https://leetcode.com/problems/maximal-rectangle/) | Hard | histogram per row + monotonic stack |  |  |  |

## 10 · Recursion and backtracking — [lesson](10_recursion_and_backtracking.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 78 | [Subsets](https://leetcode.com/problems/subsets/) | Medium | subsets: start index | ✓ |  | ✓ |
| [ ] | 17 | [Letter Combinations of a Phone Number](https://leetcode.com/problems/letter-combinations-of-a-phone-number/) | Medium | one choice per position | ✓ |  | ✓ |
| [ ] | 77 | [Combinations](https://leetcode.com/problems/combinations/) | Medium | combinations of size k |  |  |  |
| [ ] | 46 | [Permutations](https://leetcode.com/problems/permutations/) | Medium | permutations: used flags | ✓ |  | ✓ |
| [ ] | 39 | [Combination Sum](https://leetcode.com/problems/combination-sum/) | Medium | combinations + reuse + prune | ✓ | ✓ | ✓ |
| [ ] | 90 | [Subsets II](https://leetcode.com/problems/subsets-ii/) | Medium | subsets + duplicate skip | ✓ |  |  |
| [ ] | 40 | [Combination Sum II](https://leetcode.com/problems/combination-sum-ii/) | Medium | combinations + duplicate skip + prune | ✓ |  |  |
| [ ] | 47 | [Permutations II](https://leetcode.com/problems/permutations-ii/) | Medium | permutations + duplicate skip |  |  |  |
| [ ] | 131 | [Palindrome Partitioning](https://leetcode.com/problems/palindrome-partitioning/) | Medium | cut positions + prune | ✓ |  |  |
| [ ] | 79 | [Word Search](https://leetcode.com/problems/word-search/) | Medium | grid DFS: mark / unmark | ✓ | ✓ | ✓ |
| [ ] | 51 | [N-Queens](https://leetcode.com/problems/n-queens/) | Hard | board search + diagonal sets | ✓ |  |  |
| [ ] | 37 | [Sudoku Solver](https://leetcode.com/problems/sudoku-solver/) | Hard | board search, stop at first solution |  |  |  |
| [ ] | 282 | [Expression Add Operators](https://leetcode.com/problems/expression-add-operators/) | Hard | cut positions + running value |  |  |  |

## 11 · Trees and traversals — [lesson](11_trees_and_traversals.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 94 | [Binary Tree Inorder Traversal](https://leetcode.com/problems/binary-tree-inorder-traversal/) | Easy | traversal (recursive + iterative) |  |  |  |
| [ ] | 104 | [Maximum Depth of Binary Tree](https://leetcode.com/problems/maximum-depth-of-binary-tree/) | Easy | bottom-up DFS | ✓ | ✓ | ✓ |
| [ ] | 226 | [Invert Binary Tree](https://leetcode.com/problems/invert-binary-tree/) | Easy | any traversal, swap children | ✓ | ✓ | ✓ |
| [ ] | 100 | [Same Tree](https://leetcode.com/problems/same-tree/) | Easy | DFS on two trees | ✓ | ✓ |  |
| [ ] | 572 | [Subtree of Another Tree](https://leetcode.com/problems/subtree-of-another-tree/) | Easy | DFS + Same Tree | ✓ | ✓ |  |
| [ ] | 110 | [Balanced Binary Tree](https://leetcode.com/problems/balanced-binary-tree/) | Easy | bottom-up DFS (height or −1) | ✓ |  | ✓ |
| [ ] | 543 | [Diameter of Binary Tree](https://leetcode.com/problems/diameter-of-binary-tree/) | Easy | bottom-up DFS + record best | ✓ |  | ✓ |
| [ ] | 102 | [Binary Tree Level Order Traversal](https://leetcode.com/problems/binary-tree-level-order-traversal/) | Medium | BFS by levels | ✓ | ✓ | ✓ |
| [ ] | 199 | [Binary Tree Right Side View](https://leetcode.com/problems/binary-tree-right-side-view/) | Medium | BFS, last node per level | ✓ |  | ✓ |
| [ ] | 1448 | [Count Good Nodes in Binary Tree](https://leetcode.com/problems/count-good-nodes-in-binary-tree/) | Medium | top-down DFS (max so far) | ✓ |  |  |
| [ ] | 113 | [Path Sum II](https://leetcode.com/problems/path-sum-ii/) | Medium | top-down DFS + backtracking |  |  |  |
| [ ] | 236 | [Lowest Common Ancestor of a Binary Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/) | Medium | bottom-up DFS, report found nodes |  |  | ✓ |
| [ ] | 105 | [Construct Binary Tree from Preorder and Inorder Traversal](https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/) | Medium | preorder root + inorder split | ✓ | ✓ | ✓ |
| [ ] | 124 | [Binary Tree Maximum Path Sum](https://leetcode.com/problems/binary-tree-maximum-path-sum/) | Hard | bottom-up DFS + record best | ✓ | ✓ |  |
| [ ] | 297 | [Serialize and Deserialize Binary Tree](https://leetcode.com/problems/serialize-and-deserialize-binary-tree/) | Hard | preorder + null markers | ✓ | ✓ | ✓ |

## 12 · Binary search trees — [lesson](12_binary_search_trees.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 700 | [Search in a Binary Search Tree](https://leetcode.com/problems/search-in-a-binary-search-tree/) | Easy | walk down by value |  |  |  |
| [ ] | 108 | [Convert Sorted Array to Binary Search Tree](https://leetcode.com/problems/convert-sorted-array-to-binary-search-tree/) | Easy | middle as root |  |  |  |
| [ ] | 701 | [Insert into a Binary Search Tree](https://leetcode.com/problems/insert-into-a-binary-search-tree/) | Medium | walk down, attach a leaf |  |  |  |
| [ ] | 98 | [Validate Binary Search Tree](https://leetcode.com/problems/validate-binary-search-tree/) | Medium | bounds passed down / inorder | ✓ | ✓ | ✓ |
| [ ] | 230 | [Kth Smallest Element in a BST](https://leetcode.com/problems/kth-smallest-element-in-a-bst/) | Medium | inorder + early stop | ✓ | ✓ | ✓ |
| [ ] | 235 | [Lowest Common Ancestor of a Binary Search Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-search-tree/) | Medium | walk down to the split point | ✓ | ✓ | ✓ |
| [ ] | 450 | [Delete Node in a BST](https://leetcode.com/problems/delete-node-in-a-bst/) | Medium | three cases + successor |  |  |  |
| [ ] | 173 | [Binary Search Tree Iterator](https://leetcode.com/problems/binary-search-tree-iterator/) | Medium | paused iterative inorder |  |  |  |
| [ ] | 1382 | [Balance a Binary Search Tree](https://leetcode.com/problems/balance-a-binary-search-tree/) | Medium | inorder + rebuild |  |  |  |
| [ ] | 99 | [Recover Binary Search Tree](https://leetcode.com/problems/recover-binary-search-tree/) | Medium | inorder descents |  |  |  |
| [ ] | 220 | [Contains Duplicate III](https://leetcode.com/problems/contains-duplicate-iii/) | Hard | sliding window + sorted container |  |  |  |

## 13 · Heaps and priority queues — [lesson](13_heaps_and_priority_queues.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 1046 | [Last Stone Weight](https://leetcode.com/problems/last-stone-weight/) | Easy | max-heap simulation | ✓ |  |  |
| [ ] | 703 | [Kth Largest Element in a Stream](https://leetcode.com/problems/kth-largest-element-in-a-stream/) | Easy | min-heap of size k | ✓ |  |  |
| [ ] | 215 | [Kth Largest Element in an Array](https://leetcode.com/problems/kth-largest-element-in-an-array/) | Medium | min-heap of size k / quickselect | ✓ |  |  |
| [ ] | 973 | [K Closest Points to Origin](https://leetcode.com/problems/k-closest-points-to-origin/) | Medium | max-heap of size k | ✓ |  | ✓ |
| [ ] | 378 | [Kth Smallest Element in a Sorted Matrix](https://leetcode.com/problems/kth-smallest-element-in-a-sorted-matrix/) | Medium | k-way merge |  |  |  |
| [ ] | 621 | [Task Scheduler](https://leetcode.com/problems/task-scheduler/) | Medium | scheduling: max-heap + cooldown queue | ✓ |  | ✓ |
| [ ] | 767 | [Reorganize String](https://leetcode.com/problems/reorganize-string/) | Medium | greedy with a max-heap |  |  |  |
| [ ] | 1834 | [Single-Threaded CPU](https://leetcode.com/problems/single-threaded-cpu/) | Medium | scheduling: sort by arrival + ready heap |  |  |  |
| [ ] | 355 | [Design Twitter](https://leetcode.com/problems/design-twitter/) | Medium | k-way merge, newest first | ✓ |  |  |
| [ ] | 2034 | [Stock Price Fluctuation](https://leetcode.com/problems/stock-price-fluctuation/) | Medium | two heaps + lazy deletion |  |  |  |
| [ ] | 295 | [Find Median from Data Stream](https://leetcode.com/problems/find-median-from-data-stream/) | Hard | two heaps | ✓ | ✓ | ✓ |
| [ ] | 502 | [IPO](https://leetcode.com/problems/ipo/) | Hard | sort + max-heap |  |  |  |

## 14 · Graphs fundamentals — [lesson](14_graphs_fundamentals.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 733 | [Flood Fill](https://leetcode.com/problems/flood-fill/) | Easy | DFS on a grid |  |  | ✓ |
| [ ] | 1971 | [Find if Path Exists in Graph](https://leetcode.com/problems/find-if-path-exists-in-graph/) | Easy | BFS / DFS reachability |  |  |  |
| [ ] | 200 | [Number of Islands](https://leetcode.com/problems/number-of-islands/) | Medium | grid DFS, count components | ✓ | ✓ | ✓ |
| [ ] | 695 | [Max Area of Island](https://leetcode.com/problems/max-area-of-island/) | Medium | grid DFS + count cells | ✓ |  |  |
| [ ] | 547 | [Number of Provinces](https://leetcode.com/problems/number-of-provinces/) | Medium | DFS on an adjacency matrix |  |  |  |
| [ ] | 133 | [Clone Graph](https://leetcode.com/problems/clone-graph/) | Medium | traversal + old → new map | ✓ | ✓ | ✓ |
| [ ] | 785 | [Is Graph Bipartite?](https://leetcode.com/problems/is-graph-bipartite/) | Medium | BFS 2-colouring |  |  |  |
| [ ] | 994 | [Rotting Oranges](https://leetcode.com/problems/rotting-oranges/) | Medium | multi-source BFS, layers = minutes | ✓ |  | ✓ |
| [ ] | 542 | [01 Matrix](https://leetcode.com/problems/01-matrix/) | Medium | multi-source BFS from every 0 |  |  | ✓ |
| [ ] | 286 | [Walls and Gates](https://leetcode.com/problems/walls-and-gates/) (Premium) | Medium | multi-source BFS from every gate | ✓ |  |  |
| [ ] | 1091 | [Shortest Path in Binary Matrix](https://leetcode.com/problems/shortest-path-in-binary-matrix/) | Medium | BFS with 8 directions |  |  |  |
| [ ] | 417 | [Pacific Atlantic Water Flow](https://leetcode.com/problems/pacific-atlantic-water-flow/) | Medium | reverse search from both borders | ✓ | ✓ |  |
| [ ] | 130 | [Surrounded Regions](https://leetcode.com/problems/surrounded-regions/) | Medium | reverse search from the border | ✓ |  |  |
| [ ] | 127 | [Word Ladder](https://leetcode.com/problems/word-ladder/) | Hard | BFS on an implicit word graph | ✓ |  | ✓ |

## 15 · Topological sort and union–find — [lesson](15_topological_sort_and_union_find.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 997 | [Find the Town Judge](https://leetcode.com/problems/find-the-town-judge/) | Easy | in- and out-degrees |  |  |  |
| [ ] | 953 | [Verifying an Alien Dictionary](https://leetcode.com/problems/verifying-an-alien-dictionary/) | Easy | rank map + adjacent pairs |  |  |  |
| [ ] | 207 | [Course Schedule](https://leetcode.com/problems/course-schedule/) | Medium | Kahn or three-colour DFS | ✓ | ✓ | ✓ |
| [ ] | 210 | [Course Schedule II](https://leetcode.com/problems/course-schedule-ii/) | Medium | Kahn's algorithm | ✓ |  |  |
| [ ] | 802 | [Find Eventual Safe States](https://leetcode.com/problems/find-eventual-safe-states/) | Medium | three-colour DFS / Kahn on the reversed graph |  |  |  |
| [ ] | 310 | [Minimum Height Trees](https://leetcode.com/problems/minimum-height-trees/) | Medium | peel leaves (Kahn on degrees) |  |  | ✓ |
| [ ] | 323 | [Number of Connected Components in an Undirected Graph](https://leetcode.com/problems/number-of-connected-components-in-an-undirected-graph/) (Premium) | Medium | union–find component count | ✓ | ✓ |  |
| [ ] | 261 | [Graph Valid Tree](https://leetcode.com/problems/graph-valid-tree/) (Premium) | Medium | union–find + n − 1 edges | ✓ | ✓ |  |
| [ ] | 684 | [Redundant Connection](https://leetcode.com/problems/redundant-connection/) | Medium | union–find: failed union | ✓ |  |  |
| [ ] | 1319 | [Number of Operations to Make Network Connected](https://leetcode.com/problems/number-of-operations-to-make-network-connected/) | Medium | union–find: components − 1 |  |  |  |
| [ ] | 721 | [Accounts Merge](https://leetcode.com/problems/accounts-merge/) | Medium | union–find over shared e-mails |  |  | ✓ |
| [ ] | 399 | [Evaluate Division](https://leetcode.com/problems/evaluate-division/) | Medium | weighted union–find |  |  |  |
| [ ] | 269 | [Alien Dictionary](https://leetcode.com/problems/alien-dictionary/) (Premium) | Hard | edges from adjacent words + Kahn | ✓ | ✓ |  |
| [ ] | 332 | [Reconstruct Itinerary](https://leetcode.com/problems/reconstruct-itinerary/) | Hard | DFS post-order (Hierholzer) | ✓ |  |  |

## 16 · Shortest paths and MST — [lesson](16_shortest_paths_and_mst.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 743 | [Network Delay Time](https://leetcode.com/problems/network-delay-time/) | Medium | Dijkstra | ✓ |  |  |
| [ ] | 1514 | [Path with Maximum Probability](https://leetcode.com/problems/path-with-maximum-probability/) | Medium | Dijkstra on a max-heap |  |  |  |
| [ ] | 1631 | [Path With Minimum Effort](https://leetcode.com/problems/path-with-minimum-effort/) | Medium | minimax Dijkstra |  |  |  |
| [ ] | 1334 | [Find the City With the Smallest Number of Neighbors at a Threshold Distance](https://leetcode.com/problems/find-the-city-with-the-smallest-number-of-neighbors-at-a-threshold-distance/) | Medium | Floyd–Warshall |  |  |  |
| [ ] | 787 | [Cheapest Flights Within K Stops](https://leetcode.com/problems/cheapest-flights-within-k-stops/) | Medium | Bellman–Ford, k + 1 rounds | ✓ |  |  |
| [ ] | 1584 | [Min Cost to Connect All Points](https://leetcode.com/problems/min-cost-to-connect-all-points/) | Medium | MST (Prim, O(V²)) | ✓ |  |  |
| [ ] | 1135 | [Connecting Cities With Minimum Cost](https://leetcode.com/problems/connecting-cities-with-minimum-cost/) (Premium) | Medium | MST (Kruskal) |  |  |  |
| [ ] | 2290 | [Minimum Obstacle Removal to Reach Corner](https://leetcode.com/problems/minimum-obstacle-removal-to-reach-corner/) | Hard | 0-1 BFS |  |  |  |
| [ ] | 1368 | [Minimum Cost to Make at Least One Valid Path in a Grid](https://leetcode.com/problems/minimum-cost-to-make-at-least-one-valid-path-in-a-grid/) | Hard | 0-1 BFS |  |  |  |
| [ ] | 778 | [Swim in Rising Water](https://leetcode.com/problems/swim-in-rising-water/) | Hard | minimax Dijkstra | ✓ |  |  |

## 17 · Tries — [lesson](17_tries.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 208 | [Implement Trie (Prefix Tree)](https://leetcode.com/problems/implement-trie-prefix-tree/) | Medium | plain trie | ✓ | ✓ | ✓ |
| [ ] | 648 | [Replace Words](https://leetcode.com/problems/replace-words/) | Medium | shortest stored prefix |  |  |  |
| [ ] | 720 | [Longest Word in Dictionary](https://leetcode.com/problems/longest-word-in-dictionary/) | Medium | DFS through end markers |  |  |  |
| [ ] | 677 | [Map Sum Pairs](https://leetcode.com/problems/map-sum-pairs/) | Medium | totals at every node |  |  |  |
| [ ] | 1268 | [Search Suggestions System](https://leetcode.com/problems/search-suggestions-system/) | Medium | top 3 at every node / sorting + bisect |  |  |  |
| [ ] | 211 | [Design Add and Search Words Data Structure](https://leetcode.com/problems/design-add-and-search-words-data-structure/) | Medium | DFS, branch at a wildcard | ✓ | ✓ |  |
| [ ] | 421 | [Maximum XOR of Two Numbers in an Array](https://leetcode.com/problems/maximum-xor-of-two-numbers-in-an-array/) | Medium | trie over bits |  |  |  |
| [ ] | 212 | [Word Search II](https://leetcode.com/problems/word-search-ii/) | Hard | trie + grid backtracking | ✓ | ✓ |  |

## 18 · Intervals and sweep line — [lesson](18_intervals_and_sweep_line.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 252 | [Meeting Rooms](https://leetcode.com/problems/meeting-rooms/) (Premium) | Easy | sort by start, compare neighbours (free alternative: 435) | ✓ | ✓ |  |
| [ ] | 56 | [Merge Intervals](https://leetcode.com/problems/merge-intervals/) | Medium | sort by start, extend the last block | ✓ | ✓ | ✓ |
| [ ] | 57 | [Insert Interval](https://leetcode.com/problems/insert-interval/) | Medium | three phases: before, absorb, after | ✓ | ✓ | ✓ |
| [ ] | 435 | [Non-overlapping Intervals](https://leetcode.com/problems/non-overlapping-intervals/) | Medium | greedy: sort by end | ✓ | ✓ |  |
| [ ] | 452 | [Minimum Number of Arrows to Burst Balloons](https://leetcode.com/problems/minimum-number-of-arrows-to-burst-balloons/) | Medium | greedy: sort by end (closed intervals) |  |  |  |
| [ ] | 986 | [Interval List Intersections](https://leetcode.com/problems/interval-list-intersections/) | Medium | two pointers over two sorted lists |  |  |  |
| [ ] | 253 | [Meeting Rooms II](https://leetcode.com/problems/meeting-rooms-ii/) (Premium) | Medium | min-heap of end times or +1/−1 events (free alternative: 2406) | ✓ | ✓ |  |
| [ ] | 2406 | [Divide Intervals Into Minimum Number of Groups](https://leetcode.com/problems/divide-intervals-into-minimum-number-of-groups/) | Medium | +1/−1 events, closed intervals: starts first |  |  |  |
| [ ] | 1094 | [Car Pooling](https://leetcode.com/problems/car-pooling/) | Medium | weighted events or difference array |  |  |  |
| [ ] | 1851 | [Minimum Interval to Include Each Query](https://leetcode.com/problems/minimum-interval-to-include-each-query/) | Hard | sorted queries + heap with lazy deletion | ✓ |  |  |
| [ ] | 218 | [The Skyline Problem](https://leetcode.com/problems/the-skyline-problem/) | Hard | sweep line + max-heap with lazy deletion |  |  |  |

## 19 · Greedy algorithms — [lesson](19_greedy_algorithms.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 455 | [Assign Cookies](https://leetcode.com/problems/assign-cookies/) | Easy | sort both, smallest first |  |  |  |
| [ ] | 53 | [Maximum Subarray](https://leetcode.com/problems/maximum-subarray/) | Medium | Kadane: drop a negative prefix | ✓ | ✓ | ✓ |
| [ ] | 122 | [Best Time to Buy and Sell Stock II](https://leetcode.com/problems/best-time-to-buy-and-sell-stock-ii/) | Medium | take every rise |  |  |  |
| [ ] | 55 | [Jump Game](https://leetcode.com/problems/jump-game/) | Medium | farthest reach | ✓ | ✓ |  |
| [ ] | 45 | [Jump Game II](https://leetcode.com/problems/jump-game-ii/) | Medium | farthest reach, level by level | ✓ |  |  |
| [ ] | 134 | [Gas Station](https://leetcode.com/problems/gas-station/) | Medium | running balance with restart | ✓ |  |  |
| [ ] | 846 | [Hand of Straights](https://leetcode.com/problems/hand-of-straights/) | Medium | smallest card must start a group | ✓ |  |  |
| [ ] | 1899 | [Merge Triplets to Form Target Triplet](https://leetcode.com/problems/merge-triplets-to-form-target-triplet/) | Medium | drop unusable items, take the rest | ✓ |  |  |
| [ ] | 763 | [Partition Labels](https://leetcode.com/problems/partition-labels/) | Medium | last copy of each letter | ✓ |  |  |
| [ ] | 678 | [Valid Parenthesis String](https://leetcode.com/problems/valid-parenthesis-string/) | Medium | range of possible open brackets | ✓ |  |  |
| [ ] | 1029 | [Two City Scheduling](https://leetcode.com/problems/two-city-scheduling/) | Medium | exchange argument: sort by cost difference |  |  |  |
| [ ] | 135 | [Candy](https://leetcode.com/problems/candy/) | Hard | two passes, left and right |  |  |  |

## 20 · Dynamic programming fundamentals — [lesson](20_dynamic_programming_fundamentals.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 70 | [Climbing Stairs](https://leetcode.com/problems/climbing-stairs/) | Easy | count the ways: last move | ✓ | ✓ | ✓ |
| [ ] | 746 | [Min Cost Climbing Stairs](https://leetcode.com/problems/min-cost-climbing-stairs/) | Easy | best over the last move | ✓ |  |  |
| [ ] | 198 | [House Robber](https://leetcode.com/problems/house-robber/) | Medium | take or leave | ✓ | ✓ |  |
| [ ] | 213 | [House Robber II](https://leetcode.com/problems/house-robber-ii/) | Medium | take or leave on a circle: two runs | ✓ | ✓ |  |
| [ ] | 740 | [Delete and Earn](https://leetcode.com/problems/delete-and-earn/) | Medium | take or leave after grouping by value |  |  |  |
| [ ] | 322 | [Coin Change](https://leetcode.com/problems/coin-change/) | Medium | best over the last coin | ✓ | ✓ | ✓ |
| [ ] | 279 | [Perfect Squares](https://leetcode.com/problems/perfect-squares/) | Medium | coin change with squares |  |  |  |
| [ ] | 983 | [Minimum Cost For Tickets](https://leetcode.com/problems/minimum-cost-for-tickets/) | Medium | best over the last ticket |  |  |  |
| [ ] | 377 | [Combination Sum IV](https://leetcode.com/problems/combination-sum-iv/) | Medium | count ordered ways |  |  |  |
| [ ] | 91 | [Decode Ways](https://leetcode.com/problems/decode-ways/) | Medium | count the ways with conditions | ✓ | ✓ |  |
| [ ] | 139 | [Word Break](https://leetcode.com/problems/word-break/) | Medium | yes/no over prefixes | ✓ | ✓ | ✓ |
| [ ] | 152 | [Maximum Product Subarray](https://leetcode.com/problems/maximum-product-subarray/) | Medium | ends at i: keep largest and smallest | ✓ | ✓ |  |
| [ ] | 140 | [Word Break II](https://leetcode.com/problems/word-break-ii/) | Hard | list all, with a memo |  |  |  |

## 21 · Dynamic programming patterns — [lesson](21_dynamic_programming_patterns.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 62 | [Unique Paths](https://leetcode.com/problems/unique-paths/) | Medium | grid | ✓ | ✓ | ✓ |
| [ ] | 64 | [Minimum Path Sum](https://leetcode.com/problems/minimum-path-sum/) | Medium | grid |  |  |  |
| [ ] | 416 | [Partition Equal Subset Sum](https://leetcode.com/problems/partition-equal-subset-sum/) | Medium | 0/1 knapsack: backwards | ✓ |  | ✓ |
| [ ] | 494 | [Target Sum](https://leetcode.com/problems/target-sum/) | Medium | 0/1 knapsack, counting | ✓ |  |  |
| [ ] | 518 | [Coin Change II](https://leetcode.com/problems/coin-change-ii/) | Medium | unbounded knapsack, counting: coins outside | ✓ |  |  |
| [ ] | 300 | [Longest Increasing Subsequence](https://leetcode.com/problems/longest-increasing-subsequence/) | Medium | LIS: ends at i, or tails + bisect | ✓ | ✓ |  |
| [ ] | 1143 | [Longest Common Subsequence](https://leetcode.com/problems/longest-common-subsequence/) | Medium | two sequences | ✓ | ✓ |  |
| [ ] | 72 | [Edit Distance](https://leetcode.com/problems/edit-distance/) | Medium | two sequences | ✓ |  |  |
| [ ] | 97 | [Interleaving String](https://leetcode.com/problems/interleaving-string/) | Medium | two sequences | ✓ |  |  |
| [ ] | 5 | [Longest Palindromic Substring](https://leetcode.com/problems/longest-palindromic-substring/) | Medium | palindrome centres | ✓ | ✓ | ✓ |
| [ ] | 647 | [Palindromic Substrings](https://leetcode.com/problems/palindromic-substrings/) | Medium | palindrome centres | ✓ | ✓ |  |
| [ ] | 516 | [Longest Palindromic Subsequence](https://leetcode.com/problems/longest-palindromic-subsequence/) | Medium | interval DP |  |  |  |
| [ ] | 309 | [Best Time to Buy and Sell Stock with Cooldown](https://leetcode.com/problems/best-time-to-buy-and-sell-stock-with-cooldown/) | Medium | state machine | ✓ |  |  |
| [ ] | 337 | [House Robber III](https://leetcode.com/problems/house-robber-iii/) | Medium | tree DP: a pair per node |  |  |  |
| [ ] | 698 | [Partition to K Equal Sum Subsets](https://leetcode.com/problems/partition-to-k-equal-sum-subsets/) | Medium | bitmask DP |  |  |  |
| [ ] | 115 | [Distinct Subsequences](https://leetcode.com/problems/distinct-subsequences/) | Hard | two sequences, counting | ✓ |  |  |
| [ ] | 1235 | [Maximum Profit in Job Scheduling](https://leetcode.com/problems/maximum-profit-in-job-scheduling/) | Hard | take or leave + binary search |  |  | ✓ |
| [ ] | 329 | [Longest Increasing Path in a Matrix](https://leetcode.com/problems/longest-increasing-path-in-a-matrix/) | Hard | DFS with a memo | ✓ |  |  |
| [ ] | 312 | [Burst Balloons](https://leetcode.com/problems/burst-balloons/) | Hard | interval DP: which one is last | ✓ |  |  |
| [ ] | 10 | [Regular Expression Matching](https://leetcode.com/problems/regular-expression-matching/) | Hard | two sequences | ✓ |  |  |

## 22 · Bit manipulation and math — [lesson](22_bit_manipulation_and_math.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 191 | [Number of 1 Bits](https://leetcode.com/problems/number-of-1-bits/) | Easy | clear the lowest 1 | ✓ | ✓ |  |
| [ ] | 136 | [Single Number](https://leetcode.com/problems/single-number/) | Easy | XOR | ✓ |  |  |
| [ ] | 268 | [Missing Number](https://leetcode.com/problems/missing-number/) | Easy | XOR with the indexes | ✓ | ✓ |  |
| [ ] | 338 | [Counting Bits](https://leetcode.com/problems/counting-bits/) | Easy | bits + DP | ✓ | ✓ |  |
| [ ] | 190 | [Reverse Bits](https://leetcode.com/problems/reverse-bits/) | Easy | shift out, shift in | ✓ | ✓ |  |
| [ ] | 67 | [Add Binary](https://leetcode.com/problems/add-binary/) | Easy | digits with a carry |  |  | ✓ |
| [ ] | 66 | [Plus One](https://leetcode.com/problems/plus-one/) | Easy | digits with a carry | ✓ |  |  |
| [ ] | 202 | [Happy Number](https://leetcode.com/problems/happy-number/) | Easy | digits + cycle detection | ✓ |  |  |
| [ ] | 1071 | [Greatest Common Divisor of Strings](https://leetcode.com/problems/greatest-common-divisor-of-strings/) | Easy | gcd of the lengths |  |  |  |
| [ ] | 371 | [Sum of Two Integers](https://leetcode.com/problems/sum-of-two-integers/) | Medium | XOR + carry, mask | ✓ | ✓ |  |
| [ ] | 7 | [Reverse Integer](https://leetcode.com/problems/reverse-integer/) | Medium | digits, overflow | ✓ |  |  |
| [ ] | 137 | [Single Number II](https://leetcode.com/problems/single-number-ii/) | Medium | bit counts modulo 3 |  |  |  |
| [ ] | 260 | [Single Number III](https://leetcode.com/problems/single-number-iii/) | Medium | XOR, split by the lowest 1 |  |  |  |
| [ ] | 50 | [Pow(x, n)](https://leetcode.com/problems/powx-n/) | Medium | square and multiply | ✓ |  |  |
| [ ] | 204 | [Count Primes](https://leetcode.com/problems/count-primes/) | Medium | sieve |  |  |  |
| [ ] | 48 | [Rotate Image](https://leetcode.com/problems/rotate-image/) | Medium | reverse + transpose | ✓ | ✓ |  |
| [ ] | 54 | [Spiral Matrix](https://leetcode.com/problems/spiral-matrix/) | Medium | four boundaries | ✓ | ✓ | ✓ |
| [ ] | 73 | [Set Matrix Zeroes](https://leetcode.com/problems/set-matrix-zeroes/) | Medium | first row and column as marks | ✓ | ✓ |  |
| [ ] | 43 | [Multiply Strings](https://leetcode.com/problems/multiply-strings/) | Medium | school multiplication | ✓ |  |  |
| [ ] | 382 | [Linked List Random Node](https://leetcode.com/problems/linked-list-random-node/) | Medium | reservoir sampling |  |  |  |
| [ ] | 2013 | [Detect Squares](https://leetcode.com/problems/detect-squares/) | Medium | count points, use the diagonal | ✓ |  |  |

## 23 · Advanced data structures — [lesson](23_advanced_data_structures.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 307 | [Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/) | Medium | Fenwick or segment tree |  |  |  |
| [ ] | 729 | [My Calendar I](https://leetcode.com/problems/my-calendar-i/) | Medium | ordered set, check one neighbour |  |  |  |
| [ ] | 1649 | [Create Sorted Array through Instructions](https://leetcode.com/problems/create-sorted-array-through-instructions/) | Hard | Fenwick over values |  |  |  |
| [ ] | 699 | [Falling Squares](https://leetcode.com/problems/falling-squares/) | Hard | segment tree with range updates |  |  |  |
| [ ] | 2407 | [Longest Increasing Subsequence II](https://leetcode.com/problems/longest-increasing-subsequence-ii/) | Hard | segment tree, range maximum over values |  |  |  |

## 24 · String algorithms — [lesson](24_string_algorithms.ipynb)

| Done | # | Problem | Difficulty | Pattern | NC150 | B75 | G75 |
|---|---|---|---|---|---|---|---|
| [ ] | 28 | [Find the Index of the First Occurrence in a String](https://leetcode.com/problems/find-the-index-of-the-first-occurrence-in-a-string/) | Easy | KMP |  |  |  |
| [ ] | 459 | [Repeated Substring Pattern](https://leetcode.com/problems/repeated-substring-pattern/) | Easy | period from the prefix function |  |  |  |
| [ ] | 187 | [Repeated DNA Sequences](https://leetcode.com/problems/repeated-dna-sequences/) | Medium | rolling hash, 2 bits per letter |  |  |  |
| [ ] | 214 | [Shortest Palindrome](https://leetcode.com/problems/shortest-palindrome/) | Hard | prefix function on s + "#" + reversed s |  |  |  |
| [ ] | 1044 | [Longest Duplicate Substring](https://leetcode.com/problems/longest-duplicate-substring/) | Hard | rolling hash + binary search |  |  |  |
| [ ] | 2223 | [Sum of Scores of Built Strings](https://leetcode.com/problems/sum-of-scores-of-built-strings/) | Hard | Z-function |  |  |  |
