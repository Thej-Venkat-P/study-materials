# How to practise DSA — a repeatable method for problems you have never seen

**08 · DSA · Lesson 00** · ~60 min · Level: Core · Prerequisites: [Python basics](../01-python/README.md) (functions, lists, dicts, sets) · updated: 2026-12-11

## What you'll learn

- Solve an unfamiliar problem with a fixed six-step method (**UMPIRE**: understand, match, plan, implement, review, evaluate) instead of staring at a blank editor.
- Start from a **brute force** on purpose, state its cost, and find the faster version by asking where the wasted work is.
- Read the **input constraints** to guess the complexity the intended solution must have.
- Run through an **edge-case checklist** and test your code by hand before you press "Submit".
- Decide how long to struggle before looking at a hint, and how to learn from a solution you had to read.
- Use the course tracker ([problems.md](problems.md)) with **spaced repetition**, follow a 6–8 week plan, and practise the same problems in **Rust**.

## Big picture

Learning data structures and algorithms (DSA) by memorising solutions is like learning to cook by memorising 300 recipes: it works until someone hands you an ingredient you have never seen. Cooks instead learn a few dozen **techniques** — braise, emulsify, reduce — and recognise which one a dish needs. DSA works the same way. There are about twenty **patterns** (sliding window, two pointers, binary search, BFS, dynamic programming…), and most interview problems are one pattern, or two combined, wearing a costume.

So the goal of practice is not "solve many problems". It is:

1. **Recognise** which pattern a new problem needs (from its wording and constraints).
2. **Apply** the pattern's template correctly under time pressure.
3. **Explain** your reasoning and its cost out loud.

Every later lesson in this track teaches one family of patterns, with a visual step-through, a short Python template, worked problems with tests, and a graded LeetCode list. This lesson teaches the **process** you use on all of them.

| What beginners do | What works better |
|---|---|
| Read the problem once, start coding | Restate it, write 2–3 examples by hand, then plan |
| Jump to the clever solution (or give up) | Write the brute force first, then remove wasted work |
| Grind hundreds of random problems | Practise pattern by pattern, then mix |
| Look at the answer after 5 minutes, or never | Time-box: struggle productively, then take a hint |
| Solve a problem once and move on | Re-solve it after 1 day, 1 week and 1 month |
| Code in silence | Narrate: plan, trade-offs, complexity, tests |

## 1. The method: UMPIRE in six steps

**UMPIRE** is a checklist popularised by CodePath for technical interviews. Each letter is a step, and each step produces something you can write down:

| Step | Question you answer | What you write down |
|---|---|---|
| **U**nderstand | What exactly is asked? What are the inputs, outputs and limits? | A one-line restatement, 2–3 examples with expected outputs, the edge cases |
| **M**atch | Which pattern or data structure does this look like? | "Contiguous range → sliding window?", "Need fast lookups → hash map" |
| **P**lan | What are the steps, in plain words? | 4–8 lines of pseudocode, plus the expected time and space |
| **I**mplement | Translate the plan into code | Clean code with good names, one idea per line |
| **R**eview | Does it really work? | A dry run on your examples; fix bugs before running anything |
| **E**valuate | How good is it? | Time and space complexity, trade-offs, what you would improve |

```mermaid
flowchart TD
    U["Understand: restate, examples, edge cases"] --> M["Match: which pattern?"]
    M --> P["Plan: pseudocode and target complexity"]
    P --> I["Implement: code the plan"]
    I --> R["Review: dry run, tests"]
    R -->|"bug found"| I
    R --> E["Evaluate: complexity, trade-offs"]
    E -->|"too slow"| M
```

**What the diagram shows:** the steps are mostly in order, with two loops back. A bug found during review sends you back to the code, not to a rewrite from scratch. A solution that is correct but too slow sends you back to **Match**: the plan was fine, but a better pattern exists.

### A worked example

Paraphrased problem (LeetCode 217, Contains Duplicate): *given a list of integers, return `True` if any value appears at least twice.*

- **Understand.** Input: a list of up to 10⁵ integers, possibly negative. Output: a boolean. Examples: `[1, 2, 3, 1] → True`, `[1, 2, 3] → False`. Edge cases: empty list → `False`; one element → `False`; all equal → `True`.
- **Match.** "Have I seen this value before?" is a membership question. Membership questions point to a **set** (O(1) average lookup).
- **Plan.** Walk the list; for each value, if it is already in the set return `True`, else add it. After the loop, return `False`. Time O(n), space O(n).
- **Implement.**

```python
def contains_duplicate(nums):
    seen = set()
    for x in nums:
        if x in seen:      # seen before → duplicate
            return True
        seen.add(x)
    return False
```

- **Review.** Dry run on `[1, 2, 3, 1]`: seen = {1}, {1, 2}, {1, 2, 3}, then 1 is in seen → `True`. On `[]`: the loop never runs → `False`. Both match.
- **Evaluate.** O(n) time, O(n) extra space. Alternative: sort and compare neighbours — O(n log n) time but O(1) extra space if sorting in place is allowed. Saying both, with the trade-off, is what interviewers listen for.

## 2. Brute force first, then optimise

A **brute force** solution tries every possibility directly: every pair, every subarray, every subset. It is usually slow, but it is valuable for three reasons:

1. It proves you **understood** the problem: if you can't write the slow version, you can't write the fast one.
2. It gives you a **correctness reference** to test the fast version against.
3. Its cost tells you **where the waste is**, which is where the optimisation comes from.

Once you have it, look for three kinds of waste (the "BUD" questions from Gayle Laakmann McDowell's *Cracking the Coding Interview*):

- **Bottleneck:** the single slowest step. Optimise that step, not the rest.
- **Unnecessary work:** computing things you never use (e.g. checking every pair when a sorted order lets you skip most).
- **Duplicated work:** recomputing the same value again and again (overlapping windows, repeated subproblems).

Each kind of waste has standard fixes. This table is a map of the whole track:

| You notice… | Waste | Typical fix | Lesson |
|---|---|---|---|
| A nested loop searching for a partner value | unnecessary scanning | hash map / set lookup | 03 hashing |
| Re-summing overlapping ranges | duplicated work | prefix sums, sliding window | 02, 05 |
| A nested loop over a **sorted** array | unnecessary pairs | two pointers or binary search | 04, 06 |
| "Smallest *x* that works", checked one by one | bottleneck | binary search on the answer | 06 |
| Recomputing the same recursive call | duplicated work | memoisation / dynamic programming | 20, 21 |
| Repeatedly finding the min or max of a changing set | bottleneck | heap | 13 |
| Trying all orderings or subsets | huge search space | backtracking with pruning, or DP | 10, 21 |

### Let the constraints tell you the target

LeetCode states limits such as `1 <= nums.length <= 10^5`. A rule of thumb: a judged solution can afford roughly **10⁷–10⁸ simple steps** (Python sits at the low end). So the input size tells you which complexity class the intended solution is in — and therefore which patterns are even candidates:

| Input size n (up to) | Affordable time | Patterns that fit |
|---|---|---|
| 10 | O(n!) | trying all permutations, backtracking |
| 20–25 | O(2ⁿ) | all subsets, bitmask DP |
| 500 | O(n³) | triple loops, interval DP, Floyd–Warshall |
| 5 000 | O(n²) | nested loops, 2-D DP |
| 10⁵–10⁶ | O(n log n) or O(n) | sorting, heaps, binary search, hashing, two pointers, sliding window |
| 10⁹ or more (a value, not a length) | O(log n) or O(√n) | binary search on the answer, maths |

So `n ≤ 10⁵` means "an O(n²) brute force will time out — there is an O(n) or O(n log n) idea". And `n ≤ 15` is a strong hint that exponential search is intended.

## 3. The edge-case checklist

Most wrong answers on LeetCode are not wrong algorithms; they are **missed edge cases**. Before coding, and again before submitting, walk through this list and keep the ones that apply:

| Category | Ask yourself | Example of the bug it catches |
|---|---|---|
| Empty input | `[]`, `""`, `0`, no edges? | `max([])` raises `ValueError` |
| One element | Does the loop body run at all? | a pair loop that never executes and returns garbage |
| Two elements | Do two pointers meet or cross correctly? | `left < right` vs `left <= right` |
| All equal / duplicates | Does "distinct" matter? | counting the same pair twice |
| Negative numbers and zero | Do sums or products behave monotonically? | sliding window on sums with negatives |
| Sorted / reverse sorted | Worst case of your algorithm? | naive quicksort becoming O(n²) |
| Extremes | Largest values, overflow, `k = 0`, `k > n` | `i32` overflow in Rust, `nums[k]` index error |
| Strings | Upper/lower case, spaces, punctuation, Unicode | a palindrome check that forgets case |
| Graphs | Disconnected parts, cycles, self-loops | BFS from one node missing other components |
| Output format | Order of results, duplicates allowed, return vs modify in place | returning a list when the problem wants in-place |

When the problem statement is silent on one of these, **ask** (in an interview) or **assume and write the assumption down** (in practice).

## 4. Review: dry runs and stress tests

**Dry run.** Trace your code on a small example, line by line, writing the variables in a little table. It is slow the first few times and fast after a month, and it is the skill interviewers watch for most, because whiteboard code cannot be run.

| Step | x | seen | returns |
|---|---|---|---|
| 1 | 1 | {1} | |
| 2 | 2 | {1, 2} | |
| 3 | 3 | {1, 2, 3} | |
| 4 | 1 | — | `True` (1 is in seen) |

**Tests with code.** When you practise alone, keep a brute force and compare it with your fast version on many random inputs. This is called **stress testing**, and it finds bugs no hand-made example finds:

```python
import random

def contains_duplicate_brute(nums):           # obviously correct, O(n²)
    return any(nums[i] == nums[j] for i in range(len(nums)) for j in range(i + 1, len(nums)))

random.seed(0)
for trial in range(1000):
    nums = [random.randint(-5, 5) for _ in range(random.randint(0, 8))]   # small values → many duplicates
    assert contains_duplicate(nums) == contains_duplicate_brute(nums), nums
print("1000 random tests passed")
```

Small random inputs with a small value range are the trick: they hit empty lists, single elements, duplicates and negatives far more often than hand-picked tests. Every notebook in this track uses the course's `check` helper in the same spirit: normal cases plus edge cases.

## 5. Time-boxing: when to look at the solution

Struggling is where the learning happens, but struggling for two hours with no new idea is wasted time. Use a **time box** — a fixed budget of minutes — with a decision at each checkpoint:

| Difficulty | Think alone | Then | Hard stop |
|---|---|---|---|
| Easy | 15 min | take one hint | 25 min |
| Medium | 25 min | take one hint, then the approach only | 45 min |
| Hard | 35 min | hint, then the approach | 60 min |

```mermaid
flowchart TD
    S["Start the timer"] --> T["Think: UMPIRE steps U, M, P"]
    T --> Q{"New idea in the last 10 minutes?"}
    Q -->|"yes"| T
    Q -->|"no"| H["Take ONE hint: the pattern name or a key observation"]
    H --> Q2{"Can you plan it now?"}
    Q2 -->|"yes"| C["Code it yourself"]
    Q2 -->|"no, time box over"| R["Read the solution's idea, close it"]
    R --> C
    C --> N["Write a note: the key insight in one sentence"]
```

**Reading the diagram:** the rule is "no new idea for 10 minutes → take the smallest possible hint", not "stuck → read the answer". A hint can be just the pattern's name ("sliding window") — often that is enough. If you do read a solution, **close it and write the code from memory**, then mark the problem for an early re-solve. Code you typed while looking at an answer was copied, not learned.

The one-sentence note is the most valuable part. "Two Sum: store each value's index in a dict; look up `target − x` before inserting x" is something you can re-read in 10 seconds a month later.

## 6. Spaced repetition with the tracker

Memory fades on a predictable curve, and each review at the right moment flattens it. **Spaced repetition** means reviewing just before you would forget: soon after the first attempt, then at growing intervals. For DSA, "review" means **re-solving from a blank editor**, not re-reading.

A simple schedule that works:

| Review | When (after first solve) | Goal |
|---|---|---|
| 1 | next day | re-solve in under half the original time |
| 2 | after 1 week | re-solve without notes |
| 3 | after 3–4 weeks | re-solve and explain the complexity aloud |
| 4 | before an interview | read your one-sentence note; re-solve only if it feels shaky |

The track's tracker, [problems.md](problems.md), lists every problem by lesson with its difficulty and whether it belongs to the **NeetCode 150**, **Blind 75** and **Grind 75** lists. Use it like this:

- Tick `[x]` only when you solved a problem **without** looking at a solution.
- In your own copy (`problems.private.md` is never committed), add a short note after a row: the date, `hint` or `solution` if you needed help, and your one-sentence insight.
- Each week, before new problems, re-solve the ones due for review. A problem you needed a solution for goes back to review 1.

```mermaid
flowchart LR
    A["New problem"] --> B{"Solved alone?"}
    B -->|"yes"| C["Tick it, note the insight"]
    B -->|"needed help"| D["Note what you missed"]
    C --> E["Review after 1 week, then 1 month"]
    D --> F["Review tomorrow, then 1 week"]
    F --> B
    E --> G["Known: revisit before interviews"]
```

## 7. Talking while you solve

In an interview, the interviewer grades your **reasoning** as much as your code. Silence for ten minutes followed by perfect code scores worse than a clear narration that reaches the same code. A dependable script:

1. **Restate** the problem in your own words and confirm the input/output.
2. **Ask** 2–3 clarifying questions: sizes, duplicates, negative values, sorted or not, what to return when there is no answer.
3. **Walk an example** by hand, out loud.
4. **Say the brute force** and its complexity, even if you won't code it: "Checking every pair is O(n²); with n up to 10⁵ that's too slow."
5. **Propose the better idea** and its complexity; get a nod before coding.
6. **Code while narrating** the *why*, not every keystroke: "this dict maps each value to its index, so the complement lookup is O(1)".
7. **Test** on your example and one edge case, tracing the variables aloud.
8. **Finish with complexity** and one possible improvement or trade-off.

```mermaid
sequenceDiagram
    participant C as Candidate
    participant I as Interviewer
    C->>I: Restate the problem, ask about limits and edge cases
    I-->>C: Clarifications
    C->>I: Brute force and its cost
    C->>I: Better idea and its cost
    I-->>C: Go ahead
    C->>I: Code while explaining
    C->>I: Dry run on an example and an edge case
    C->>I: Final complexity and trade-offs
```

Useful phrases: "Let me make sure I understand…", "My first idea is the brute force, which costs…", "The repeated work here is…, so I'll store…", "Let me trace this with the example…". If you get stuck, say what you are thinking — interviewers can only give hints to a candidate whose thoughts they can hear.

## 8. A 6–8 week plan that follows the lessons

This plan assumes about **8–10 hours a week**: one lesson (or two short ones) plus its practice list, with the first session of each week spent on reviews. Problems come from each lesson's "Practice on LeetCode" table and the tracker.

| Week | Lessons | Focus | New problems |
|---|---|---|---|
| 1 | 00 how to practise, [01 complexity analysis](01_complexity_analysis.ipynb), [02 arrays and prefix sums](02_arrays_and_prefix_sums.ipynb), [03 hashing](03_hashing.ipynb) | the method; Big-O; prefix sums; hash maps and sets | 12–15 (mostly Easy) |
| 2 | [04 two pointers](04_two_pointers.ipynb), [05 sliding window](05_sliding_window.ipynb), [06 binary search](06_binary_search.ipynb) | the three "linear scan" patterns and binary search | 15–18 |
| 3 | [07 sorting](07_sorting_algorithms.ipynb), [08 linked lists](08_linked_lists.ipynb), [09 stacks, queues and monotonic structures](09_stacks_queues_and_monotonic_structures.ipynb) | in-place manipulation; monotonic stack | 15 |
| 4 | [10 recursion and backtracking](10_recursion_and_backtracking.ipynb), [11 trees and traversals](11_trees_and_traversals.ipynb), [12 binary search trees](12_binary_search_trees.ipynb) | recursion; DFS/BFS on trees | 15–18 |
| 5 | [13 heaps](13_heaps_and_priority_queues.ipynb), [14 graphs](14_graphs_fundamentals.ipynb), [15 topological sort and union–find](15_topological_sort_and_union_find.ipynb) | priority queues; graph traversal | 15 |
| 6 | [16 shortest paths and MST](16_shortest_paths_and_mst.ipynb), [17 tries](17_tries.ipynb), [18 intervals and sweep line](18_intervals_and_sweep_line.ipynb), [19 greedy](19_greedy_algorithms.ipynb) | weighted graphs; interval tricks; greedy proofs | 15 |
| 7 | [20](20_dynamic_programming_fundamentals.ipynb) and [21](21_dynamic_programming_patterns.ipynb) dynamic programming | state design; 1-D and 2-D DP | 15–18 |
| 8 | [22 bit manipulation and maths](22_bit_manipulation_and_math.ipynb); [23](23_advanced_data_structures.ipynb)–[24](24_string_algorithms.ipynb) (stretch); mixed review | timed mixed sets; mock interviews | 10 + reviews |

Two adjustments:
- **Six weeks:** from week 3 on, take one extra lesson a week, and skip the stretch lessons 23–24.
- **From week 4 on**, do one **mixed** session per week: 3 random problems from earlier lessons, under interview conditions (45 minutes each, talking aloud). Mixed practice is what trains *recognition*, because the lesson title no longer tells you the pattern.

## 9. Practising the same problems in Rust

Every DSA lesson ends with an **In Rust** box: the lesson's pattern written in Rust with LeetCode's Rust signatures, plus a module of exercises you can run locally. The course's Cargo workspace is in `09-rust/code/`:

- `exercises/src/dsa_NN_<topic>.rs` — functions with `todo!()` bodies and unit tests. Fill them in and run `cargo test -p exercises dsa_05` (from `09-rust/code`) for [lesson 05](05_sliding_window.ipynb), for example. See [the lesson 05 module](../09-rust/code/exercises/src/dsa_05_sliding_window.rs).
- `solutions/src/dsa_NN_<topic>.rs` — the same functions solved, with the same tests. Look only after you pass or give up.

LeetCode's Rust template wraps every function in an empty `Solution` struct and passes owned values:

```rust
pub struct Solution; // LeetCode declares this for you

impl Solution {
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        let mut seen = std::collections::HashSet::new();
        // insert returns false when the value was already present
        !nums.into_iter().all(|x| seen.insert(x))
    }
}
```

A good routine: solve a problem in Python first (faster to experiment), then **port** it to Rust the next day as your first review. The port forces you to think about details Python hides:

| Python | Rust | Watch out for |
|---|---|---|
| `len(nums)` is an `int` | `nums.len()` is a `usize` (unsigned) | `i - 1` when `i == 0` panics in debug builds — compare before subtracting |
| ints never overflow | `i32` overflows at about 2.1 × 10⁹ | sums and products: widen to `i64` |
| `dict`, `set` | `HashMap`, `HashSet` (`std::collections`) | `entry(k).or_insert(0)` for counting |
| negative indexes, slicing | no negative indexes; `&v[a..b]` slices | index with `usize` only |
| `None` for "no node" | `Option<Box<ListNode>>`, `Option<Rc<RefCell<TreeNode>>>` | taking ownership while walking a list |

The Rust track's data-structures section starts with [Complexity and DSA in Rust](../09-rust/05-data-structures/01_complexity_and_dsa_in_rust.md), which covers LeetCode's Rust shape, casts between `i32` and `usize`, and overflow — read it before your first Rust port.

## Visualize it

The whole practice loop, from one problem to the next review, fits in one picture:

```mermaid
flowchart TD
    L["Study one lesson: pattern, template, worked problems"] --> P["Pick the next problem from its practice list"]
    P --> U["UMPIRE with a time box"]
    U --> S{"Solved alone?"}
    S -->|"yes"| T["Tick it in the tracker, write the insight"]
    S -->|"no"| H["Hint or solution idea, then re-code from memory"]
    H --> Q["Schedule a re-solve tomorrow"]
    T --> W["Schedule re-solves after 1 week and 1 month"]
    Q --> R["Weekly review session"]
    W --> R
    R --> M["From week 4: mixed timed sets and mock interviews"]
    M --> P
```

**Reading the diagram:** two kinds of sessions feed each other. *New-problem* sessions follow the lesson order; *review* sessions pull from the tracker by due date. The arrow from mixed sets back to new problems is the point: once patterns are familiar, practice shifts from "learn the pattern" to "recognise the pattern without the lesson title".

## Common mistakes

- **Coding before understanding.** Ten minutes of coding the wrong problem costs more than two minutes of restating it → always write examples first.
- **Skipping the brute force.** Without it you have nothing to test against and no map of the waste → write it, or at least say it and its cost.
- **Reading the solution too early, or never.** Both waste time → use the time box and the smallest useful hint.
- **Copying a solution and ticking the box.** Recognition is not recall → re-code from a blank editor, and tick only unaided solves.
- **Grinding random problems from day one.** Without patterns, each problem is a new puzzle → go lesson by lesson first, then mix.
- **Never re-solving.** Most solutions are forgotten within weeks → schedule reviews in the tracker.
- **Ignoring the constraints line.** It tells you the target complexity → read it before choosing an approach.
- **Testing only the given example.** The judge's hidden tests are edge cases → use the checklist and a stress test.
- **Practising in silence for interviews.** Narration is a separate skill → do at least one talk-aloud session a week from week 4.

## Interview corner

**Q1. Walk me through how you approach a problem you have never seen.**

<details><summary>Answer</summary>

I restate it and confirm inputs, outputs and limits, then work two or three small examples by hand, including an edge case. I look at the constraints to estimate the target complexity and ask which pattern fits — for example, a contiguous range suggests a sliding window, "have I seen this before" suggests a hash set. I state the brute force and its cost, then remove the wasted work, plan in pseudocode, code it, dry-run it on my examples and finish with the time and space complexity.
</details>

**Q2. Your solution works but is O(n²). The interviewer asks for better. What do you do?**

<details><summary>Answer</summary>

Find where the time goes. In an O(n²) solution it is usually an inner loop that searches for something (replace the search with a hash map lookup, or with two pointers / binary search if the data is or can be sorted) or that recomputes something overlapping (replace it with a running total, prefix sums or a window). I also check the constraints: if n is 10⁵, the target is O(n log n) or O(n), which narrows the candidates.
</details>

**Q3. You're stuck. What do you do?**

<details><summary>Answer</summary>

Say what I am thinking so the interviewer can steer me. Then try concrete moves: solve a smaller or special case (sorted input, all positive, n = 2), simplify the output (just "does one exist?"), list the patterns that match the input shape, or think about what data structure would make the slow step fast. Working an example slowly by hand often reveals the invariant.
</details>

**Q4. How do you test code you can't run?**

<details><summary>Answer</summary>

A dry run: pick a small example and trace the variables line by line in a table, then repeat for one or two edge cases (empty input, one element, duplicates, negatives). I check loop boundaries and off-by-one conditions specifically, and that every path returns the right type.
</details>

**Q5. How do the input constraints help you?**

<details><summary>Answer</summary>

They bound the affordable complexity. Around 10⁷–10⁸ simple steps fit in a time limit, so n ≤ 20 allows O(2ⁿ), n ≤ 5 000 allows O(n²), and n ≤ 10⁵ needs O(n log n) or O(n). Constraints on values matter too: values up to 10⁹ in a "find the minimum speed" problem suggest binary search on the answer; small value ranges allow counting arrays instead of sorting.
</details>

**Q6. You've seen this exact problem before. What do you say?**

<details><summary>Answer</summary>

Be honest: "I've seen something similar." Then solve it properly anyway — restate, discuss the brute force and the optimisation, code and test it. The interviewer is grading the reasoning, and will often switch to a variant, which only the reasoning survives.
</details>

## Exercises

These are thinking exercises: write your answer on paper first, then open the model answer.

### Exercise 1 — constraints to complexity (easy)

For each constraint, give the largest complexity you can afford and one pattern that fits: (a) `1 <= n <= 12`; (b) `1 <= nums.length <= 10^5`; (c) `1 <= n <= 2000` for a problem on pairs of indexes; (d) `1 <= x <= 2^31 - 1` where you must find a number related to x; (e) `1 <= n <= 20` where you choose a subset.

<details><summary>Solution</summary>

| Case | Affordable | Pattern |
|---|---|---|
| (a) n ≤ 12 | O(n!) or O(n · 2ⁿ) | permutations by backtracking |
| (b) n ≤ 10⁵ | O(n log n) or O(n) | sorting, hashing, two pointers, sliding window, heap |
| (c) n ≤ 2 000, pairs | O(n²) (4 × 10⁶ steps) | double loop or 2-D DP is fine |
| (d) x up to ~2.1 × 10⁹ | O(log x) or O(√x) | binary search on the answer, maths |
| (e) n ≤ 20, subsets | O(2ⁿ) or O(n · 2ⁿ) (~2 × 10⁷) | subset backtracking, bitmask |
</details>

### Exercise 2 — edge cases for a simple task (easy)

Task: *return the second-largest distinct value in a list of integers, or `None` if there isn't one.* List at least six inputs you would test, with the expected output.

<details><summary>Solution</summary>

- `[]` → `None` (empty)
- `[7]` → `None` (one element)
- `[5, 5, 5]` → `None` (all equal: no second **distinct** value)
- `[3, 9]` → `3` (two elements)
- `[9, 9, 3]` → `3` (duplicate of the maximum)
- `[-4, -1, -7]` → `-4` (all negative: a "best = 0" initialisation would wrongly return 0)
- `[1, 2, 3, 4]` and `[4, 3, 2, 1]` → `3` (sorted and reverse sorted)

The duplicate-of-the-maximum and all-negative cases catch the two most common bugs.
</details>

### Exercise 3 — UMPIRE on a new problem (medium)

Paraphrased problem: *given a list of meeting times as `[start, end]` pairs, decide whether one person could attend all of them.* Write the U, M, P and E steps (no code needed).

<details><summary>Solution</summary>

- **U:** input up to ~10⁴ intervals; output a boolean. Is a meeting ending at 10 compatible with one starting at 10? (Usually yes — ask.) Examples: `[[0, 30], [5, 10], [15, 20]] → False`; `[[7, 10], [2, 4]] → True`. Edge cases: no meetings → `True`; one meeting → `True`; touching meetings.
- **M:** the brute force compares every pair, O(n²). Order matters for overlap → **sort by start time**; then only neighbours can overlap (the intervals lesson, 18).
- **P:** sort by start; for each consecutive pair, if `next.start < prev.end` return `False`; return `True`.
- **E:** O(n log n) time for the sort, O(1) extra space if sorting in place (Python's sort uses up to O(n) temporary memory). The sort is the bottleneck and cannot be avoided by comparison-based methods in general.
</details>

### Exercise 4 — diagnose a study routine (medium)

A friend has solved 350 LeetCode problems over a year, mostly by picking the "problem of the day", but freezes in interviews on Medium problems. What would you change, concretely?

<details><summary>Solution</summary>

- **No pattern structure:** random problems never build recognition. Go through the patterns in order (this track), 8–15 problems each.
- **No reviews:** many of the 350 are forgotten. Re-solve the NeetCode 150 / Grind 75 subset on a spaced schedule; track unaided solves only.
- **No time pressure:** add a time box and, from week 4, mixed timed sets.
- **No narration:** practise aloud weekly, or do mock interviews; freezing is often a communication problem, not a knowledge problem.
- **Check the notes:** if there are no one-sentence insights, start writing them.
</details>

### Exercise 5 — optimise with BUD (medium)

Brute force: *count pairs `i < j` with `nums[i] + nums[j] == k`* by checking every pair. Name its complexity, the waste, and an O(n) plan.

<details><summary>Solution</summary>

The double loop is O(n²). The waste is **unnecessary work**: for each `j` it scans all earlier elements looking for one specific value, `k - nums[j]`. Replace the scan with a lookup: walk the list once, keeping a dict `count` of values seen so far; for each `x`, add `count[k - x]` to the answer, then increment `count[x]`. Each step is O(1) on average, so the whole thing is O(n) time and O(n) space. Checking the complement *before* inserting `x` is what keeps `i < j` and avoids pairing `x` with itself.
</details>

### Exercise 6 — plan your reviews (hard)

On Monday you solve A (alone), B (needed a hint) and C (needed the solution). On Wednesday you solve D (alone). Using the schedule in section 6, list which problems you re-solve on each day of the next two weeks.

<details><summary>Solution</summary>

Count days from Monday = day 0. "Alone" → reviews after 1 day, 1 week, 3–4 weeks. "Hint" or "solution" → treat as a new attempt: review after 1 day, and if that goes well, 1 week later.

| Day | Re-solve |
|---|---|
| Tue (1) | A, B, C (one day after the first attempt) |
| Thu (3) | D (one day after Wednesday, day 2) |
| next Mon (7) | A (one week after its first solve) |
| next Tue (8) | B, C (one week after a successful day-1 re-solve) |
| next Wed (9) | D (one week after its first solve) |
| any failure | that problem restarts: next day, then 1 week |

Then A, B, C and D get their third review 3–4 weeks later. The exact days matter less than the principle: problems you struggled with come back sooner and more often.
</details>

## Recap

- Use **UMPIRE** for every problem: understand (examples, edge cases), match a pattern, plan in pseudocode, implement, review with a dry run, evaluate the complexity.
- Write or say the **brute force** first; then remove the bottleneck, unnecessary work and duplicated work.
- The **constraints line** gives the target complexity: n ≤ 20 → exponential is fine; n ≤ 10⁵ → O(n log n) or better.
- Run the **edge-case checklist** (empty, one element, duplicates, negatives, extremes, format) and stress-test against the brute force.
- **Time-box** your attempts; take the smallest hint that unblocks you; re-code solutions from memory and write a one-sentence insight.
- **Re-solve** on a spaced schedule using the tracker; tick only unaided solves.
- Follow the lessons in order for 6–8 weeks, add mixed timed sets from week 4, and port solutions to **Rust** as your first review.

## Go deeper

- [CodePath — UMPIRE interview strategy](https://guides.codepath.org/compsci/UMPIRE-Interview-Strategy) — the original description of the six steps, with examples.
- [Tech Interview Handbook — Coding interview techniques](https://www.techinterviewhandbook.org/coding-interview-techniques/) — what to do in each phase of an interview, and how to get unstuck.
- [Tech Interview Handbook — Grind 75](https://www.techinterviewhandbook.org/grind75/) — a schedule generator that adapts the problem list to the weeks and hours you have.
- [NeetCode roadmap](https://neetcode.io/roadmap) — the NeetCode 150 arranged as a dependency graph of patterns, with a video per problem.
- [How to Solve It (Wikipedia)](https://en.wikipedia.org/wiki/How_to_Solve_It) — Pólya's four-step method (understand, plan, carry out, look back) that UMPIRE descends from.
- [Spaced repetition (Wikipedia)](https://en.wikipedia.org/wiki/Spaced_repetition) — the research behind reviewing at growing intervals.

**Next:** [lesson 01 — Complexity analysis](01_complexity_analysis.ipynb).
