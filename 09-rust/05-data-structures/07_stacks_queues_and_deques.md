# Stacks, queues and deques — `Vec`, `VecDeque` and the monotonic patterns

**09 · Rust › Data structures · Lesson 07** · ~75 min · Level: Core · Prerequisites: [Lesson 06 — BTreeMap and BTreeSet](06_btreemap_and_btreeset_sorted_containers.md), [Lesson 02 — Vec and slices internals](02_vec_and_slices_internals.md), [Lesson 01 — Complexity and DSA in Rust](01_complexity_and_dsa_in_rust.md), [Lesson 10 — Collections](../01-basics/10_collections.md), [Python stacks, queues and thread-safe queues](../../01-python/04-data-structures/08_stacks_queues_and_thread_safe_queues.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run -p examples --bin d07_stacks_queues_and_deques` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_stacks_queues` · solutions in `code/solutions/src/ds_stacks_queues.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Use a `Vec` as a stack and a `VecDeque` as a queue and a deque, and say what each operation costs.
- Explain how `VecDeque` works inside (a ring buffer) and what `as_slices` and `make_contiguous` show about it.
- Write a breadth-first search with a queue and the **monotonic stack** pattern (next greater element, histogram).
- Write the **monotonic deque** pattern (sliding-window maximum) and know why it is O(n).
- Implement a queue from two stacks and a stack with an O(1) minimum.
- Pick the right thread-safe queue: `mpsc::channel`, `sync_channel`, or `Mutex<VecDeque>` with a `Condvar`.

## Big picture

A **stack** is last-in, first-out: the last item you put on is the first to come off, like a pile of plates. A **queue** is first-in, first-out: the first person in line is served first. A **deque** ("deck", double-ended queue) lets you add and remove at **both** ends. Three tiny interfaces, and a surprising share of interview problems: matching brackets, undo history, depth-first search (stack), breadth-first search and schedulers (queue), and the "next bigger element" family (monotonic stack and deque).

| Structure | Add | Remove | Rust type | Python |
|---|---|---|---|---|
| stack (LIFO) | `push` | `pop` | `Vec<T>` | `list` with `append`/`pop` |
| queue (FIFO) | `push_back` | `pop_front` | `VecDeque<T>` | `collections.deque` |
| deque | `push_front`/`push_back` | `pop_front`/`pop_back` | `VecDeque<T>` | `collections.deque` |
| blocking queue between threads | `send` | `recv` | `mpsc::channel` | `queue.Queue` |

## From Python

| Python | Rust |
|---|---|
| `stack = []`, `stack.append(x)`, `stack.pop()` | `let mut stack = Vec::new();` `stack.push(x)`, `stack.pop()` (returns `Option<T>`) |
| `stack[-1]` | `stack.last()` (`Option<&T>`) |
| `if stack:` | `if !stack.is_empty()` |
| `from collections import deque`, `deque([1, 2])` | `VecDeque::from([1, 2])` |
| `dq.append(x)` / `dq.appendleft(x)` | `dq.push_back(x)` / `dq.push_front(x)` |
| `dq.popleft()` / `dq.pop()` | `dq.pop_front()` / `dq.pop_back()` (both return `Option`) |
| `dq[0]`, `dq[-1]` | `dq.front()`, `dq.back()` (or `dq[0]`; no negative indexing) |
| `dq[i]` (O(n) in the middle) | `dq[i]` (O(1); panics if out of range) |
| `dq.rotate(n)` (right) | `dq.rotate_right(n)` / `dq.rotate_left(n)` |
| `deque(maxlen=k)` | none: `push_back` then `if dq.len() > k { dq.pop_front(); }` |
| `queue.Queue()` | `mpsc::channel()` (single consumer) |
| `queue.Queue(maxsize=n)` | `mpsc::sync_channel(n)` |

The mental-model shifts:

1. **Empty means `None`, not an exception.** `stack.pop()` on an empty stack returns `None`; Python raises `IndexError`. That makes `while let Some(x) = stack.pop()` the natural loop.
2. **`list.pop(0)` has a Rust twin you must avoid.** `Vec::remove(0)` shifts every item, O(n), just like Python. Use `VecDeque::pop_front`, which is O(1).
3. **No negative indices.** `dq[-1]` is not a thing (and an `i32` index is a type error, section 2). Use `back()`.
4. **A `Vec` has no `peek` method.** `last()` returns a shared reference, which stays borrowed while you hold it (section 1).

## 1. `Vec` as a stack

A `Vec` is already a stack: `push` and `pop` work at the end, amortised O(1) ([lesson 02](02_vec_and_slices_internals.md)), and `last()` / `last_mut()` peek without removing.

```rust
let mut stack: Vec<i32> = Vec::new();
for x in [10, 20, 30] { stack.push(x); }
println!("{stack:?} {:?}", stack.last());
println!("{:?} {:?} {:?} {:?}", stack.pop(), stack.pop(), stack.pop(), stack.pop());
```

```text
== 1. Vec as a stack ==
  stack = [10, 20, 30], peek = Some(30)
  pop = Some(30), then Some(20), Some(10), None
  balanced("([]{})") = true
  balanced("([)]") = false
  balanced("((") = false
  balanced("") = true
```

**What just happened:** the stack grew to `[10, 20, 30]`, so the top is 30. Four pops returned 30, 20, 10 and then `None`: popping an empty stack is not an error in Rust, just a `None` you must handle. The `balanced` lines run the classic **bracket matcher**: for each opening bracket push the closing bracket you expect; for any other character pop the stack and require it to match. `"([)]"` fails because the `)` meets an expected `]`; `"(("` fails because the stack is not empty at the end (unclosed brackets); the empty string is balanced.

```rust
fn balanced(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            _ => if stack.pop() != Some(c) { return false; },
        }
    }
    stack.is_empty()
}
```

Peeking borrows the stack: a reference from `last()` blocks any change to the stack while you still use it.

```rust
let mut stack = vec![1, 2, 3];
let top = stack.last().unwrap();
stack.push(4);
println!("top was {top}");
```

```text
error[E0502]: cannot borrow `stack` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let top = stack.last().unwrap();
  |               ----- immutable borrow occurs here
4 |     stack.push(4);
  |     ^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("top was {top}");
  |                        --- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
```

**How to read it:** `top` is a reference *into* the vector; `push` might reallocate the buffer and leave `top` dangling, so the compiler refuses. Copy the value out (`let top = *stack.last().unwrap();`) when you need it after a push. In loops the same rule is why DSA code writes `while let Some(&j) = stack.last() { … stack.pop(); }`: the `&j` pattern copies the index out of the reference, ending the borrow before `pop`.

## 2. `VecDeque`: a ring buffer

`VecDeque<T>` is a growable **ring buffer**: one block of memory plus a `head` position and a length. Items are stored in order starting at `head`, and when they run past the end of the block they **wrap around** to the start. Pushing or popping at either end only moves `head` or the length: O(1), no shifting. Indexing is O(1) too (`head + i`, modulo the capacity).

```text
logical order (what you iterate):   -1   0   1   2   3
one physical layout (8 slots):    [ 1 | 2 | 3 | . | . | . | -1 | 0 ]
                                    0   1   2   3   4   5    6    7
                                                             ^ head (slot 6); the data wraps from slot 7 to slot 0
```

The first line is the *logical* order. In memory, `push_front` on a fresh buffer has nowhere to go to the left of slot 0, so it takes a slot at the **end** of the block and the data wraps (the second line is a layout consistent with the output below; the exact slots are an implementation detail). `as_slices` shows the two physical pieces (in logical order: first the piece starting at the head, then the wrapped piece):

```rust
let mut dq: VecDeque<i32> = VecDeque::with_capacity(8);
for x in 1..=3 { dq.push_back(x); }
dq.push_front(0);
dq.push_front(-1);
println!("{dq:?} {:?}", dq.as_slices());
dq.make_contiguous();
println!("{:?}", dq.as_slices());
```

```text
== 2. VecDeque is a ring buffer ==
  after push_back 1,2,3: [1, 2, 3], as_slices = ([1, 2, 3], [])
  after push_front 0,-1: [-1, 0, 1, 2, 3], as_slices = ([-1, 0], [1, 2, 3])
  dq[0] = -1, dq[4] = 3, front = Some(-1), back = Some(3)
  after make_contiguous: as_slices = ([-1, 0, 1, 2, 3], [])
  pop_front = Some(-1), pop_back = Some(3)
  after rotate_left(1): [1, 2, 0]
  into a Vec: [1, 2, 0]
```

**What just happened:** after three `push_back`s the data is one contiguous piece. After two `push_front`s the deque *prints* as `[-1, 0, 1, 2, 3]` (logical order) but `as_slices` reveals two physical pieces, `[-1, 0]` and `[1, 2, 3]`: the buffer wrapped. That is why a `VecDeque` cannot hand you one `&[T]` for free. `make_contiguous()` moves things around (O(n) at most) so the whole content is one slice and returns that `&mut [T]`; after it `as_slices` is `([-1, 0, 1, 2, 3], [])`. Use it when you need slice methods such as `sort`, `binary_search` or `iter().rev()` on a slice. `pop_front` and `pop_back` removed the two ends, and `rotate_left(1)` moved the front item to the back, turning `[0, 1, 2]` into `[1, 2, 0]`. (The exact physical layout, such as which slot `push_front` uses, is an implementation detail that may differ between Rust versions; the logical order never does.)

A `VecDeque` is not indexable by a signed integer, and out-of-range access panics:

```rust
let q: VecDeque<i32> = VecDeque::from([1, 2, 3]);
let i: i32 = 1;
println!("{}", q[i]);
```

```text
error[E0308]: mismatched types
 --> src/main.rs:6:22
  |
6 |     println!("{}", q[i]);
  |                      ^ expected `usize`, found `i32`
  |
help: you can convert an `i32` to a `usize` and panic if the converted value doesn't fit
  |
6 |     println!("{}", q[i.try_into().unwrap()]);
  |                       ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
```

(Indexing with a valid `usize` on a too-short deque, such as `q[0]` on an empty one, compiles and panics with `out of bounds access`.) **How to read it:** the index type is `usize`; cast with `i as usize` after checking the sign, as in [lesson 01](01_complexity_and_dsa_in_rust.md). Prefer `get(i)` (returns `Option`) when the index comes from data.

The costs, as a table:

| Operation | `VecDeque` | `Vec` |
|---|---|---|
| `push_back` / `pop_back` | O(1) amortised | O(1) amortised |
| `push_front` / `pop_front` | O(1) amortised | **O(n)** (`insert(0, …)`, `remove(0)`) |
| `dq[i]`, `front`, `back` | O(1) | O(1) |
| insert / remove in the middle | O(min(i, n - i)) | O(n - i) |
| as one `&[T]` | `make_contiguous()`, O(n) at most | free |
| memory | one block, with spare capacity | one block, with spare capacity |

## 3. BFS with a queue

**Breadth-first search** visits a graph layer by layer: first the start, then everything one edge away, then two edges away, and so on. A queue gives exactly that order: items discovered earlier are processed earlier. That makes BFS the tool for the **shortest path in an unweighted graph** ([lesson 11](11_graphs_union_find_and_arenas.md) goes deep).

```rust
let graph: Vec<Vec<usize>> = vec![vec![1, 2], vec![3], vec![3, 4], vec![5], vec![5], vec![]];
let mut dist = vec![usize::MAX; graph.len()];     // MAX = not reached yet
let mut queue = VecDeque::from([0usize]);
dist[0] = 0;
while let Some(u) = queue.pop_front() {
    for &v in &graph[u] {
        if dist[v] == usize::MAX {
            dist[v] = dist[u] + 1;
            queue.push_back(v);
        }
    }
}
```

```text
== 3. BFS with a queue ==
  distances from 0 = [0, 1, 1, 2, 2, 3]
```

**What just happened:** node 0 leads to 1 and 2 (distance 1), those lead to 3 and 4 (distance 2: 3 is reachable from both 1 and 2, but it is queued once, by the first to find it), and 5 is a third step away. The `dist[v] == usize::MAX` test doubles as the "visited" check. Using `VecDeque` matters: `Vec::remove(0)` in the same loop would make BFS quadratic.

## 4. The monotonic stack: "next greater element"

A **monotonic stack** keeps its items in sorted order (always increasing or always decreasing from bottom to top) by popping anything that breaks the order before pushing. It answers "for each element, where is the next bigger one?" in a single pass.

Daily Temperatures ([LeetCode 739](https://leetcode.com/problems/daily-temperatures/), Medium): for each day, how many days until a warmer one (0 if never)?

- Keep a stack of **indices** of days still waiting for a warmer day. Their temperatures are non-increasing from bottom to top (a colder day on top of a warmer one would have been answered already).
- When today is warmer than the day on top of the stack, that day's wait is `i - j`; pop it and look at the next one.
- Then push today.

```rust
fn daily_temperatures(t: &[i32]) -> Vec<i32> {
    let mut answer = vec![0; t.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, &x) in t.iter().enumerate() {
        while let Some(&j) = stack.last() {
            if t[j] >= x { break; }
            answer[j] = (i - j) as i32;
            stack.pop();
        }
        stack.push(i);
    }
    answer
}
```

```text
== 4. monotonic stack: next warmer day ==
  temps  = [73, 74, 75, 71, 69, 72, 76, 73]
  answer = [1, 1, 4, 2, 1, 1, 0, 0]
```

**What just happened:** day 0 (73) is answered by day 1 (74): 1 day. Day 2 (75) waits until day 6 (76): 4 days. Days 3 and 4 (71, 69) wait for day 5 (72): 2 and 1 days. Days 6 and 7 never see a warmer day and keep their 0. Each index is pushed once and popped at most once, so although there is a `while` loop inside the `for`, the total work is **O(n)**: the amortised argument from [lesson 02](02_vec_and_slices_internals.md). `i - j` cannot underflow because `j` was pushed at an earlier iteration.

The same shape solves Largest Rectangle in Histogram ([LeetCode 84](https://leetcode.com/problems/largest-rectangle-in-histogram/), Hard): keep indices with **increasing** heights; when a shorter bar arrives, every taller bar on the stack ends there, and its rectangle extends back to the item below it on the stack (exercise 6).

## 5. The monotonic deque: sliding-window maximum

Sliding Window Maximum ([LeetCode 239](https://leetcode.com/problems/sliding-window-maximum/), Hard): the maximum of every window of `k` consecutive numbers. Rescanning each window costs O(n·k). A **monotonic deque** does it in O(n).

- The deque holds **indices** whose values **decrease from front to back**. The front is always the maximum of the current window.
- A new value makes every smaller value at the back useless: they are older *and* smaller, so they can never be a maximum again. Pop them from the back, then push the new index.
- If the front index has slid out of the window (`front + k <= i`), pop it from the front.

```mermaid
flowchart TD
    A["next index i"] --> B{"back value <= nums[i] ?"}
    B -->|"yes"| C["pop_back"]
    C --> B
    B -->|"no"| D["push_back(i)"]
    D --> E{"front index outside the window ?"}
    E -->|"yes"| F["pop_front"]
    E -->|"no"| G{"window full (i + 1 >= k) ?"}
    F --> G
    G -->|"yes"| H["output nums[front]"]
    G -->|"no"| A
    H --> A
```

```rust
fn window_max(nums: &[i32], k: usize) -> Vec<i32> {
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::new();
    for i in 0..nums.len() {
        while dq.back().is_some_and(|&j| nums[j] <= nums[i]) { dq.pop_back(); }
        dq.push_back(i);
        if dq.front().is_some_and(|&j| j + k <= i) { dq.pop_front(); }
        if i + 1 >= k { out.push(nums[dq[0]]); }
    }
    out
}
```

```text
== 5. monotonic deque: sliding-window maximum ==
  nums = [1, 3, -1, -3, 5, 3, 6, 7], k = 3
  max  = [3, 3, 5, 5, 6, 7]
```

**What just happened:** windows `[1,3,-1]`, `[3,-1,-3]`, `[-1,-3,5]`, `[-3,5,3]`, `[5,3,6]`, `[3,6,7]` have maxima 3, 3, 5, 5, 6, 7. When 5 arrived, it popped `-1` and `-3` and the earlier `3` from the back (all smaller and older), so 5 alone led the deque. Every index enters and leaves the deque once, hence O(n). The code compares `j + k <= i` instead of `i - k >= j` and never subtracts from a `usize` that could be smaller.

## 6. A queue from two stacks, and a stack with a minimum

Two classic design questions use `Vec` stacks only.

**Queue from two stacks** (Implement Queue using Stacks, [LeetCode 232](https://leetcode.com/problems/implement-queue-using-stacks/), Easy): push onto an `input` stack. To pop or peek, look at an `output` stack: when it is empty, move **everything** from `input` into it. The move reverses the order, so the oldest item ends up on top.

```rust
let (mut input, mut output): (Vec<i32>, Vec<i32>) = (Vec::new(), Vec::new());
for x in [1, 2, 3] { input.push(x); }
while let Some(x) = input.pop() { output.push(x); }
println!("{output:?}");
```

```text
== 6. a queue from two stacks ==
  input emptied into output: [3, 2, 1] (oldest on top)
  dequeue: Some(1), Some(2)
```

**What just happened:** pushing 1, 2, 3 and then moving them one by one into `output` produced `[3, 2, 1]`, whose top (the end of the `Vec`) is 1, the first item pushed. Popping gave 1 then 2: first-in, first-out. A single operation can cost O(n) (the move), but each item moves **at most once**, so any sequence of `n` operations costs O(n) in total: **O(1) amortised** per operation. The trick is to refill `output` only when it is empty; refilling earlier would break the order.

**Min stack** (Min Stack, [LeetCode 155](https://leetcode.com/problems/min-stack/), Medium): `push`, `pop`, `top` and `get_min` all in O(1). Store with each value the smallest value in the stack *up to and including it*: `(value, running_min)`. The minimum after a pop is simply the pair underneath. Exercises 2 and 3 implement both.

## 7. Thread-safe queues

Python's `queue.Queue` is a thread-safe queue with blocking `get`/`put`. A plain `VecDeque` shared between threads is a data race that the compiler rejects, so Rust offers three safe shapes (the thread basics are in [advanced lesson 01](../03-advanced/01_concurrency_threads_and_channels.md)):

| Need | Use | Notes |
|---|---|---|
| many producers, one consumer | `mpsc::channel()` | `Sender` is `Clone`; the `Receiver` is not |
| the same, with back-pressure | `mpsc::sync_channel(cap)` | `send` blocks while `cap` items wait |
| many consumers, or custom logic (peek, priorities) | `Arc<(Mutex<VecDeque<T>>, Condvar)>` | you write the waiting loop |

```rust
let (tx, rx) = mpsc::channel::<u64>();
for id in 0..3u64 {
    let tx = tx.clone();
    thread::spawn(move || for i in 1..=100 { tx.send(id * 1000 + i).unwrap(); });
}
drop(tx);                                    // the receiver ends when every sender is gone
let (count, sum) = rx.iter().fold((0, 0), |(c, s), x| (c + 1, s + x));
```

```text
== 7. thread-safe queues ==
  mpsc channel: 300 messages, sum = 315150
  bounded channel (capacity 2): [1, 2, 3, 4, 5, 6]
  Mutex<VecDeque> + Condvar worker total = 55
```

**What just happened:** three producer threads sent 100 numbers each; the order of arrival varies between runs, but the count (300) and the sum (`100·1000·(0+1+2) + 3·5050 = 315150`) cannot. `rx.iter()` ends only because the original `tx` was dropped too: forgetting that `drop(tx)` makes the loop wait forever. The bounded channel (capacity 2) made the producer wait whenever two items were already queued; the receiver still saw 1 to 6 in order, since there is one producer. The last line is a hand-built blocking queue: the consumer sleeps in `wait_while` while the deque is empty, the producer pushes and calls `notify_one`, and a `None` item is the "no more work" signal; the worker added 1 to 10 and returned 55. Use channels first, and write the `Mutex` + `Condvar` version only when you need something a channel cannot do (several consumers sharing one queue is the usual reason).

## Visualize it

```text
monotonic stack for temps = [73, 74, 75, 71, 69, 72, 76, 73]   (stack holds days, shown with temperature)

 day  temp   action                                   stack after (bottom -> top)
  0    73    push                                     [0:73]
  1    74    74 > 73: answer[0] = 1, pop; push        [1:74]
  2    75    75 > 74: answer[1] = 1, pop; push        [2:75]
  3    71    71 < 75: push                            [2:75, 3:71]
  4    69    69 < 71: push                            [2:75, 3:71, 4:69]
  5    72    72 > 69: answer[4] = 1; 72 > 71: answer[3] = 2; 72 < 75: stop; push
                                                      [2:75, 5:72]
  6    76    76 > 72: answer[5] = 1; 76 > 75: answer[2] = 4; push
                                                      [6:76]
  7    73    73 < 76: push                            [6:76, 7:73]
 end   --    days 6 and 7 stay 0
```

**Reading the plot:** the stack is a waiting room of days that have not found a warmer successor yet. Its temperatures never increase from bottom to top, which is the "monotonic" part. A new day either pops several waiting days (it is warmer than them, so it answers them all at once) or joins the queue. Rows 5 and 6 show the pop loops: day 5 resolves two days, day 6 resolves two more and clears the stack. Each day enters once and leaves once: 8 pushes, 6 pops, no day touched twice.

## Common mistakes

- **Using `Vec` as a queue with `remove(0)`.** It shifts every item (O(n)), so a BFS or simulation becomes quadratic. Use `VecDeque::pop_front`.
- **Holding `last()` or `front()` across a push or pop.** E0502: the reference points into the buffer. Copy the value out first (`let top = *stack.last().unwrap();`) or use `while let Some(&x) = stack.last()`.
- **`unwrap()` on `pop()` in the middle of an algorithm.** An empty stack then panics. Use `while let`, `if let Some(…)`, or `is_some_and(…)`.
- **Putting values in a monotonic stack when you need indices.** Distances and window bounds need positions; store indices and look the values up in the original slice.
- **Forgetting to flush the monotonic stack at the end.** Elements left on the stack have no next greater item (answer 0) or, in the histogram problem, extend to the end. Process a sentinel (height 0) or handle the leftovers after the loop.
- **Subtracting indices that may be smaller.** `i - k` underflows a `usize` when `i < k`. Compare `j + k <= i` instead (section 5).
- **Refilling the two-stack queue's output too early.** Move items only when the output stack is empty, otherwise new items jump ahead of older ones.
- **Forgetting `drop(tx)` before iterating the `Receiver`.** The loop never ends while any `Sender`, including your original, is alive.
- **Sharing a `VecDeque` between threads without a lock.** It does not compile (a data race): use a channel, or `Arc<Mutex<VecDeque<_>>>`.
- **Assuming `VecDeque` is one slice.** `as_slices` can return two pieces; call `make_contiguous` before slice-only methods like `sort`.

## Interview corner

**Q1. How do you implement a stack and a queue in Rust, and what do the operations cost?**

<details><summary>Answer</summary>

A stack is a `Vec`: `push`, `pop` and `last` are O(1) (amortised for `push`). A queue is a `VecDeque`: `push_back` and `pop_front` are O(1) amortised. A queue built on `Vec` with `remove(0)` is O(n) per dequeue, which is the mistake to avoid. Both `pop` and `pop_front` return `Option`, so an empty container is handled in the types.
</details>

**Q2. How does `VecDeque` work inside?**

<details><summary>Answer</summary>

It is a growable ring buffer: a single heap block with a head position and a length. Elements are stored in logical order from the head, wrapping around the end of the block. Pushing or popping at either end moves the head or the length, so it is O(1); indexing is O(1) as `(head + i)` modulo the capacity. Because of the wrap, the contents can be two slices (`as_slices`); `make_contiguous` rearranges them into one. When the buffer is full it reallocates and copies, which is amortised O(1) like `Vec`.
</details>

**Q3. What is a monotonic stack and what problems does it solve?**

<details><summary>Answer</summary>

A stack kept sorted (increasing or decreasing) by popping every item that would break the order before pushing the new one. Each element is pushed and popped at most once, so the whole pass is O(n). It answers "next greater / smaller element", "days until warmer", stock span, and the largest rectangle in a histogram, by resolving all the popped elements at the moment the new element arrives.
</details>

**Q4. Explain the sliding-window maximum in O(n).**

<details><summary>Answer</summary>

Keep a deque of indices whose values decrease from front to back. For each new element, pop smaller values from the back (older and smaller, they can never be the maximum), push the new index, and pop the front if it has left the window. The front is then the maximum of the window. Every index enters and leaves once: O(n) total. The naive approach, rescanning each window, is O(n·k).
</details>

**Q5. Implement a queue with two stacks. What is the complexity?**

<details><summary>Answer</summary>

Push onto `input`. To pop or peek, if `output` is empty move every item from `input` to `output` (this reverses their order), then pop from `output`. One call can cost O(n), but each item is moved at most once, so any sequence of `n` operations costs O(n): O(1) amortised. Refill only when `output` is empty to keep first-in, first-out order.
</details>

**Q6. How do you design a stack that returns its minimum in O(1)?**

<details><summary>Answer</summary>

Store `(value, min_so_far)` pairs: pushing computes `min(value, previous_min)`, popping removes the pair, and `get_min` reads the top pair. All four operations are O(1) with O(n) extra space. A variant keeps a second stack of minima and pushes onto it only when a value is less than or equal to the current minimum.
</details>

**Q7. A producer and a consumer thread share a queue. What are the options in Rust?**

<details><summary>Answer</summary>

`std::sync::mpsc::channel` for any number of producers and one consumer; `sync_channel(n)` when the producer must be slowed down by a bounded buffer; `Arc<Mutex<VecDeque<T>>>` with a `Condvar` when several consumers pull from one queue or you need operations a channel lacks. The compiler rejects sharing a bare `VecDeque` across threads. Dropping all senders is how a receiver learns that the stream has ended.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_stacks_queues.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_stacks_queues` (from `09-rust/code`) until all six tests pass. Reference solutions: `09-rust/code/solutions/src/ds_stacks_queues.rs`. The LeetCode classes keep LeetCode's exact `new` and method signatures.

### Exercise 1 — Valid Parentheses (easy)

`Solution::is_valid(s: String) -> bool` ([LeetCode 20](https://leetcode.com/problems/valid-parentheses/), Easy): the string contains only `()[]{}`; are the brackets closed by the same type, in the right order?

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn is_valid(s: String) -> bool {
        let mut stack: Vec<u8> = Vec::new();
        for b in s.bytes() {
            match b {
                b'(' => stack.push(b')'),
                b'[' => stack.push(b']'),
                b'{' => stack.push(b'}'),
                _ => {
                    if stack.pop() != Some(b) {
                        return false;
                    }
                }
            }
        }
        stack.is_empty()
    }
}
```
Pushing the *expected closer* instead of the opener makes the check a single comparison: `stack.pop() != Some(b)` is true for a wrong bracket and for an empty stack (nothing was open). Leftovers mean unclosed brackets, hence `stack.is_empty()` at the end. Working on `bytes()` is fine because the input is ASCII.
</details>

### Exercise 2 — Min Stack (medium)

`MinStack` ([LeetCode 155](https://leetcode.com/problems/min-stack/), Medium): `new`, `push(val)`, `pop()`, `top() -> i32`, `get_min() -> i32`, all O(1).

<details><summary>Solution</summary>

```rust
/// LeetCode 155 — Min Stack: push, pop, top and the minimum, all in O(1).
pub struct MinStack {
    items: Vec<(i32, i32)>, // (value, smallest value in the stack up to and including it)
}

impl MinStack {
    pub fn new() -> Self {
        MinStack { items: Vec::new() }
    }

    pub fn push(&mut self, val: i32) {
        let min = self.items.last().map_or(val, |&(_, m)| m.min(val));
        self.items.push((val, min));
    }

    pub fn pop(&mut self) {
        self.items.pop();
    }

    pub fn top(&self) -> i32 {
        self.items.last().unwrap().0
    }

    pub fn get_min(&self) -> i32 {
        self.items.last().unwrap().1
    }
}
```
Every entry stores the minimum of everything beneath it and itself, so popping restores the previous minimum for free. `map_or(val, …)` handles the first push.
</details>

### Exercise 3 — Queue from two stacks (medium)

`MyQueue` ([LeetCode 232](https://leetcode.com/problems/implement-queue-using-stacks/), Easy): `new`, `push(x)`, `pop() -> i32`, `peek() -> i32`, `empty() -> bool`, using only `Vec` stacks. Check the receiver types (`&self` or `&mut self`) in LeetCode's template when you submit.

<details><summary>Solution</summary>

```rust
/// LeetCode 232 — Implement Queue using Stacks.
pub struct MyQueue {
    input: Vec<i32>,  // new items are pushed here
    output: Vec<i32>, // items are popped from here, oldest on top
}

impl MyQueue {
    pub fn new() -> Self {
        MyQueue {
            input: Vec::new(),
            output: Vec::new(),
        }
    }

    pub fn push(&mut self, x: i32) {
        self.input.push(x);
    }

    pub fn pop(&mut self) -> i32 {
        self.peek();
        self.output.pop().unwrap()
    }

    pub fn peek(&mut self) -> i32 {
        if self.output.is_empty() {
            // Moving everything reverses the order, so the oldest item ends up on top.
            while let Some(x) = self.input.pop() {
                self.output.push(x);
            }
        }
        *self.output.last().unwrap()
    }

    pub fn empty(&self) -> bool {
        self.input.is_empty() && self.output.is_empty()
    }
}
```
`peek` does the refill (only when `output` is empty) and `pop` reuses it. Each item moves from `input` to `output` once, so the operations are O(1) amortised.
</details>

### Exercise 4 — Daily Temperatures (medium)

`Solution::daily_temperatures(temperatures: Vec<i32>) -> Vec<i32>` ([LeetCode 739](https://leetcode.com/problems/daily-temperatures/), Medium): for each day, the number of days until a warmer temperature, or 0.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut answer = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new(); // indices whose temperatures decrease from bottom to top
        for (i, &t) in temperatures.iter().enumerate() {
            while let Some(&j) = stack.last()
                && temperatures[j] < t
            {
                answer[j] = (i - j) as i32;
                stack.pop();
            }
            stack.push(i);
        }
        answer
    }
}
```
The stack holds the indices of days still waiting. A warmer day resolves every waiting day colder than it. The `while let … && …` is a let chain (edition 2024) that copies the index out of `last()` before `pop`, avoiding the E0502 of section 1.
</details>

### Exercise 5 — Sliding Window Maximum (hard)

`Solution::max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32>` ([LeetCode 239](https://leetcode.com/problems/sliding-window-maximum/), Hard): the maximum of every window of `k` consecutive numbers, in O(n).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let mut deque: VecDeque<usize> = VecDeque::new(); // values decrease from front to back
        let mut out = Vec::new();
        for i in 0..nums.len() {
            while deque.back().is_some_and(|&j| nums[j] <= nums[i]) {
                deque.pop_back(); // can never be a maximum again
            }
            deque.push_back(i);
            if deque.front().is_some_and(|&j| j + k <= i) {
                deque.pop_front(); // slid out of the window
            }
            if i + 1 >= k {
                out.push(nums[*deque.front().unwrap()]);
            }
        }
        out
    }
}
```
The deque keeps indices with decreasing values; its front is the window maximum. `j + k <= i` tests "slid out" without subtracting from a `usize`.
</details>

### Exercise 6 — Largest Rectangle in Histogram (hard)

`Solution::largest_rectangle_area(heights: Vec<i32>) -> i32` ([LeetCode 84](https://leetcode.com/problems/largest-rectangle-in-histogram/), Hard): bars of width 1 and the given heights; the area of the largest rectangle inside the histogram. Heights are at most 10⁴ and there are at most 10⁵ bars, so the answer fits an `i32`.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let n = heights.len();
        let mut stack: Vec<usize> = Vec::new(); // indices with increasing heights
        let mut best = 0;
        for i in 0..=n {
            let h = if i == n { 0 } else { heights[i] }; // a final height 0 flushes the stack
            while let Some(&top) = stack.last()
                && heights[top] >= h
            {
                stack.pop();
                let left = stack.last().map_or(0, |&l| l + 1); // first index of the bar's span
                best = best.max(heights[top] * (i - left) as i32);
            }
            stack.push(i);
        }
        best
    }
}
```
The stack holds indices with increasing heights. When a bar of height `h` arrives, every taller bar on the stack ends at `i`: its rectangle is as tall as that bar and as wide as the span from just above the item beneath it on the stack (`left`) up to `i`. The final iteration uses `h = 0` as a sentinel, which flushes the stack, so no leftover handling is needed.
</details>

## Recap

- A `Vec` is a stack (`push`, `pop`, `last`); a `VecDeque` is a queue and a deque (`push_back`, `pop_front`, and the two mirror operations), all O(1) amortised. `Vec::remove(0)` is O(n).
- `VecDeque` is a ring buffer: logical order is stable, physical storage can be two slices; `make_contiguous` makes it one.
- Empty containers give `None`, not exceptions; use `while let Some(x) = …` and copy values out of `last()` before mutating.
- BFS is a loop around `pop_front` and `push_back`; use `usize::MAX` or a visited array to avoid requeueing.
- Monotonic stack (indices, pop while the order is broken) and monotonic deque (also pop from the front when the window moves) turn nested loops into O(n).
- A queue from two stacks refills its output only when empty (amortised O(1)); a min stack stores the running minimum with each value.
- Between threads use `mpsc::channel` or `sync_channel`; reach for `Mutex<VecDeque>` + `Condvar` only when a channel is not enough.

## Go deeper

- [std docs — VecDeque](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) — the exact API, including `as_slices`, `make_contiguous` and `rotate_left`.
- [std docs — std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html) — channels, `sync_channel` and what happens when senders or the receiver are dropped.
- [The Rust Programming Language — Using message passing to transfer data between threads](https://doc.rust-lang.org/book/ch16-02-message-passing.html) — the book's walkthrough of channels.
- [Python docs — collections.deque](https://docs.python.org/3/library/collections.html#collections.deque) — the Python counterpart, with `maxlen` and `rotate`.
- [Wikipedia — Circular buffer](https://en.wikipedia.org/wiki/Circular_buffer) — the ring-buffer idea behind `VecDeque`, with the full/empty ambiguity and its fixes.
- LeetCode, practise in this order: [Valid Parentheses](https://leetcode.com/problems/valid-parentheses/) (Easy) · [Implement Queue using Stacks](https://leetcode.com/problems/implement-queue-using-stacks/) (Easy) · [Min Stack](https://leetcode.com/problems/min-stack/) (Medium) · [Daily Temperatures](https://leetcode.com/problems/daily-temperatures/) (Medium) · [Sliding Window Maximum](https://leetcode.com/problems/sliding-window-maximum/) (Hard) · [Largest Rectangle in Histogram](https://leetcode.com/problems/largest-rectangle-in-histogram/) (Hard).

**Next:** [lesson 08 — Heaps and priority queues](08_heaps_and_priority_queues.md).
