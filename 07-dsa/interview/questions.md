<!-- kb_id: cs-dsa-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — DSA

**Style:** beginner-detailed · **Count:** 10

Complexity and core patterns for interviews.

### Q1. What is Big-O?
**Level:** Basic  
**Tags:** complexity

**Terms to know:**
- **Big-O:** Upper-bound growth rate of time/space as n grows.
- **n:** Input size.

**Answer:**
Describes how runtime/memory scales—not wall-clock ms. Prefer O(n log n) sorts over O(n²) for large n.

**Example:**
binary search O(log n)

**Self-check:** Best vs average vs worst?

### Q2. Explain a hash map and two-sum.
**Level:** Basic  
**Tags:** hash

**Terms to know:**
- **Hash map:** Key→value average O(1) lookup.
- **Collision:** Two keys hash to same bucket.

**Answer:**
Store seen values; for each x check if target-x exists—classic O(n) two-sum.

**Example:**
nums=[2,7,11], target=9 → [0,1]

**Self-check:** Worst-case hash map?

### Q3. Array vs linked list?
**Level:** Basic  
**Tags:** list

**Terms to know:**
- **Array:** Contiguous indexed memory.
- **Linked list:** Nodes with next pointers.

**Answer:**
Arrays: O(1) index, cache-friendly; lists: O(1) insert at known node, O(n) scan.

**Example:**
random access → array

**Self-check:** When list wins?

### Q4. Stack vs queue?
**Level:** Basic  
**Tags:** stack

**Terms to know:**
- **Stack:** LIFO.
- **Queue:** FIFO.

**Answer:**
Stack for undo/DFS/parens; queue for BFS/scheduling.

**Example:**
valid parentheses with stack

**Self-check:** Deque?

### Q5. BFS vs DFS?
**Level:** Intermediate  
**Tags:** graph

**Terms to know:**
- **BFS:** Level-order; shortest path in unweighted graphs.
- **DFS:** Go deep; backtracking/recursion.

**Answer:**
BFS uses queue; DFS stack/recursion. Choose by problem structure.

**Example:**
shortest path in maze → BFS

**Self-check:** When DFS for cycles?

### Q6. Binary search requirements?
**Level:** Intermediate  
**Tags:** bs

**Terms to know:**
- **Sorted:** Monotonic order needed for classic BS.
- **Invariant:** Condition that stays true each step.

**Answer:**
Works on sorted arrays or monotonic predicates; careful mid overflow and inclusive bounds.

**Example:**
first True in boolean array

**Self-check:** Off-by-one tip?

### Q7. Tree vs graph?
**Level:** Intermediate  
**Tags:** tree

**Terms to know:**
- **Tree:** Connected acyclic graph with root.
- **DAG:** Directed acyclic graph.

**Answer:**
Trees have unique paths; graphs may have cycles—need visited sets.

**Example:**
org chart vs web links

**Self-check:** Detect cycle how?

### Q8. Sorting interview picks?
**Level:** Intermediate  
**Tags:** sort

**Terms to know:**
- **Merge sort:** Stable O(n log n), extra space.
- **Quick sort:** Avg O(n log n), in-place-ish.

**Answer:**
Know merge/quick/heap; when data almost sorted, insertion can shine.

**Example:**
sort then two-pointer

**Self-check:** Stability meaning?

### Q9. Dynamic programming idea?
**Level:** Advanced  
**Tags:** dp

**Terms to know:**
- **DP:** Solve via overlapping subproblems + optimal substructure.
- **Memoization:** Cache recursive results.

**Answer:**
Define state, recurrence, base cases; bottom-up or top-down memo.

**Example:**
fib / knapsack

**Self-check:** Greedy vs DP?

### Q10. How practice DSA for DS roles?
**Level:** Intermediate  
**Tags:** career

**Terms to know:**
- **Pattern:** Reusable approach (two pointers, sliding window).

**Answer:**
Focus hashmaps, two pointers, BFS/DFS, heaps, basic DP—enough for most DS/MLE screens; depth for SWE-heavy roles.

**Example:**
top-k with heap

**Self-check:** What skip early?

<!-- module_map: see ../README.md curriculum (16 modules) | updated 2026-07-26 -->
