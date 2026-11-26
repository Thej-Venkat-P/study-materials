# Linked lists in Rust — `ListNode`, `take()`, and the index arena

**09 · Rust › Data structures · Lesson 09** · ~90 min · Level: Core · Prerequisites: [Lesson 08 — Heaps and priority queues](08_heaps_and_priority_queues.md), [Lesson 07 — Stacks, queues and deques](07_stacks_queues_and_deques.md), [Lesson 05 — HashMap and HashSet internals](05_hashmap_and_hashset_internals.md), [Lesson 07 — References and borrowing](../01-basics/07_references_and_borrowing.md), [Lesson 06 — Smart pointers and interior mutability](../02-intermediate/06_smart_pointers_and_interior_mutability.md), [Python collections module](../../01-python/04-data-structures/04_collections_module.ipynb) · updated: 2026-11-22

> **Run the example:** `cargo run --release -p examples --bin d09_linked_lists_in_rust` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_linked_lists` · solutions in `code/solutions/src/ds_linked_lists.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Explain why a linked list fights Rust's ownership rules and why `Option<Box<ListNode>>` solves it.
- Use LeetCode's exact `ListNode` and its `new`, and write helpers that build and print a list.
- Use `take()`, `as_ref()`, `as_mut()` and the "cursor" idioms to reverse, merge, split and edit a list without `unsafe`.
- Read the real compiler errors that linked lists produce (E0072, E0499, E0505, E0506, E0507) and fix each.
- Describe `std::collections::LinkedList` and why DSA code rarely uses it.
- Build a doubly linked list two ways (`Rc<RefCell<…>>` with `Weak`, and an index arena) and write an LRU cache with a `HashMap` and an arena.

## Big picture

A **linked list** is a chain of nodes; each node holds a value and a pointer to the next node. Unlike an array, the nodes can live anywhere in memory, and inserting or removing a node means re-pointing one or two links: no shifting. That is why linked lists fill the interview question bank: "reverse a list", "merge two sorted lists", "remove the n-th node from the end". They exercise pointer manipulation.

In practice linked lists are rare. A `Vec` or `VecDeque` is faster for almost everything because the CPU cache loves contiguous memory and every list node is a separate heap allocation. In Rust there is a second cost: a list is a data structure where **many things want to point at the same node**, and Rust's ownership says each value has exactly one owner. You will learn the patterns that make it work, because LeetCode's list problems give you `ListNode` and expect you to use it.

| Operation | singly linked list | `Vec` |
|---|---|---|
| read the i-th item | O(i) | O(1) |
| push / pop at the front | O(1) | O(n) |
| push at the back | O(n) (O(1) with a tail pointer) | O(1) amortised |
| insert / remove after a node you hold | O(1) | O(n) |
| search | O(n) | O(n) |
| memory | one allocation per node + a pointer | one block |

## From Python

```python
class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next
```

| Python | Rust |
|---|---|
| `node = ListNode(5)` | `let node = ListNode::new(5);` |
| `node.next = other` (shares the node) | `node.next = Some(Box::new(other))` (**moves** it: one owner) |
| `while cur:` | `while let Some(node) = cur {` |
| `cur = cur.next` | `cur = &node.next;` (a borrow) or `cur = node.next;` (a move) |
| `prev, cur = cur, cur.next` | `cur = node.next.take(); node.next = prev; prev = Some(node);` |
| `dummy = ListNode(0)` | `let mut dummy = ListNode::new(0);` (same trick) |
| `None` | `None` |
| a list may contain a cycle (Floyd's algorithm detects it) | **impossible** with `Box`: each node has one owner, so a `Box` list is a tree |

The mental-model shifts:

1. **Assignment moves ownership.** In Python `a.next = b` makes two names for one node. In Rust the node moves into `a.next` and `b` is gone. To "advance a pointer" you either **borrow** (`&node.next`) or **take ownership** (`node.next`).
2. **`next` is an `Option` that you must open.** There is no null. `None` ends the list, and every step is a `match` or an `if let`.
3. **`take()` is the swiss-army knife.** `slot.take()` moves the value out of an `Option` and leaves `None` behind, which is how you detach a node without leaving the list half-owned.
4. **Cycles cannot be built from `Box`.** For a doubly linked list or a graph you need `Rc` and `Weak`, or indices into a `Vec` (sections 8 and 9).

## 1. LeetCode's `ListNode`

LeetCode gives Rust solutions exactly this definition (as of November 2026; it is a comment in the problem's code editor):

```rust
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}
```

Why `Option<Box<ListNode>>`? A struct that contains itself directly would have infinite size. The compiler says so:

```rust
struct ListNode {
    val: i32,
    next: Option<ListNode>,
}
```

```text
error[E0072]: recursive type `ListNode` has infinite size
 --> src/main.rs:1:1
  |
1 | struct ListNode {
  | ^^^^^^^^^^^^^^^
2 |     val: i32,
3 |     next: Option<ListNode>,
  |                  -------- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
3 |     next: Option<Box<ListNode>>,
  |                  ++++        +
```

**How to read it:** a `ListNode` would contain an `Option<ListNode>`, which contains a `ListNode`, and so on forever. A `Box<T>` is a pointer to a heap value, always the size of one address, so `Option<Box<ListNode>>` has a fixed size. The `Option` provides the end of the list (`None`); the `Box` provides the **single owner**: the previous node owns the next one, so the whole list is owned by its head.

```rust
let small = from_vec(&[1, 2]);
println!("{small:?}");
println!("{} bytes, {} bytes", size_of::<ListNode>(), size_of::<Option<Box<ListNode>>>());
```

```text
== 1. LeetCode's ListNode ==
  Some(ListNode { val: 1, next: Some(ListNode { val: 2, next: None }) })
  as a Vec: [3, 1, 4, 1, 5]
  size of ListNode = 16 bytes, of Option<Box<ListNode>> = 8 bytes
```

**What just happened:** `from_vec` (below) built the two-node list; its `Debug` output nests: the first node holds `val: 1` and a `next` that holds the second node, whose `next` is `None`. (`Box` prints as the thing it points to.) A node takes 16 bytes (4 for the `i32`, padding, 8 for the pointer), and an `Option<Box<…>>` takes just 8 bytes, the size of the pointer: Rust stores `None` as the null address, so the "optional" costs nothing.

Tests need a way to build and read lists. These two helpers appear in the example and in the exercises module; the LeetCode judge builds the lists for you.

```rust
pub fn from_vec(values: &[i32]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &val in values.iter().rev() {
        head = Some(Box::new(ListNode { val, next: head }));   // each new node becomes the head
    }
    head
}

pub fn to_vec(head: &Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut cur = head;                       // a shared borrow of the slot that holds the node
    while let Some(node) = cur {
        out.push(node.val);
        cur = &node.next;
    }
    out
}
```

`from_vec` builds from the **back**: the last value becomes a node with `next: None`, and each earlier value becomes a new head whose `next` is the list built so far (`next: head` *moves* the old head into the new node). No tail pointer is needed.

## 2. Traversal: a cursor that borrows

To walk a list without consuming it, keep a **cursor** of type `&Option<Box<ListNode>>`: a shared reference to the slot that holds the current node. `while let Some(node) = cur` opens the slot, and `cur = &node.next` moves the cursor to the next slot.

```rust
let list = from_vec(&[4, 8, 15, 16, 23, 42]);
let (mut len, mut sum, mut cur) = (0, 0, &list);
while let Some(node) = cur {
    len += 1;
    sum += node.val;
    cur = &node.next;
}
```

```text
== 2. traversal with shared references ==
  len = 6, sum = 108, list still usable: [4, 8, 15, 16, 23, 42]
```

**What just happened:** the loop read all six nodes (`4 + 8 + 15 + 16 + 23 + 42 = 108`) and the list is intact afterwards, because the cursor only ever borrowed. Walking costs O(n). Replace `&` by `&mut` throughout and you get a cursor that can **change** the list; replace the borrow by ownership (`cur = node.next;`) and the traversal **consumes** the list. Almost every linked-list solution is one of these three kinds of walk.

## 3. The ownership idioms: `take`, `as_ref`, `as_mut`

| You hold | You want | Write |
|---|---|---|
| `Option<Box<ListNode>>` (owned) | to read the node | `if let Some(node) = &opt` or `opt.as_ref()` |
| `Option<Box<ListNode>>` | to edit the node | `opt.as_mut()` → `Option<&mut Box<ListNode>>` |
| a `&mut Option<Box<ListNode>>` slot | to move the node out, leaving `None` | `slot.take()` |
| a node you own | to detach its tail | `node.next.take()` |
| a slot | to replace the content and get the old one | `std::mem::replace(slot, new)` |
| `Option<Box<ListNode>>` | a `&ListNode` (no `Box` layer) | `opt.as_deref()` |

The mistakes follow a pattern. This function tries to pop the first node of a list given as `&mut Option<Box<ListNode>>`:

```rust
fn pop_front(list: &mut Option<Box<ListNode>>) -> Option<i32> {
    match list {
        Some(node) => {
            *list = node.next;
            Some(node.val)
        }
        None => None,
    }
}
```

```text
error[E0506]: cannot assign to `*list` because it is borrowed
  --> src/main.rs:13:13
   |
12 |         Some(node) => {
   |              ---- `*list` is borrowed here
13 |             *list = node.next;
   |             ^^^^^ `*list` is assigned to here but it was already borrowed
14 |             Some(node.val)
   |                  -------- borrow later used here

error[E0507]: cannot move out of `node.next` which is behind a mutable reference
  --> src/main.rs:13:21
   |
13 |             *list = node.next;
   |                     ^^^^^^^^^ move occurs because `node.next` has type `Option<Box<ListNode>>`, which does not implement the `Copy` trait
   |
help: consider cloning the value if the performance cost is acceptable
   |
13 |             *list = node.next.clone();
   |                              ++++++++
```

**How to read it:** two errors, one cause. `match list` on a `&mut` reference makes `node` a `&mut Box<ListNode>` **borrowed from `*list`**. Then `*list = …` assigns to the slot while `node` is still alive (E0506), and `node.next` tries to move a field out of a borrow (E0507): you cannot leave a hole behind a reference. The compiler's `.clone()` hint compiles but copies the whole rest of the list: never take it for a list. The fix is to move the whole node out first with `take()`:

```rust
fn pop_front(list: &mut Option<Box<ListNode>>) -> Option<i32> {
    list.take().map(|node| {          // `list` is now None; we own the node
        *list = node.next;            // put the rest back
        node.val
    })
}
```

A second classic is the **tail cursor**: append at the end of a list by walking a `&mut` cursor.

```rust
fn push_back(head: &mut Option<Box<ListNode>>, val: i32) {
    let mut cur = head;
    while let Some(node) = cur.as_mut() {
        cur = &mut node.next;
    }
    *cur = Some(Box::new(ListNode::new(val)));
}
```

```text
error[E0506]: cannot assign to `*cur` because it is borrowed
  --> src/main.rs:15:5
   |
12 |     while let Some(node) = cur.as_mut() {
   |                            --- `*cur` is borrowed here
...
15 |     *cur = Some(Box::new(ListNode::new(val)));
   |     ^^^^
   |     |
   |     `*cur` is assigned to here but it was already borrowed
   |     borrow later used here
```

**How to read it:** when the loop ends, the compiler (as of Rust 1.99) still thinks the borrow made by `cur.as_mut()` in the last, failed `while let` lives on, so assigning to `*cur` conflicts. Restructure so the borrow is never held across the loop test: test with `is_some()` (a short-lived shared borrow) and advance with a fresh `&mut`:

```rust
fn push_back(head: &mut Option<Box<ListNode>>, val: i32) {
    let mut cur = head;
    while cur.is_some() {
        cur = &mut cur.as_mut().unwrap().next;
    }
    *cur = Some(Box::new(ListNode::new(val)));   // `cur` now points at the empty slot at the end
}
```

The example runs this version (`push_back 10, 20, 30` gives `[10, 20, 30]`). The pattern "a cursor that always points at a **slot** (`&mut Option<…>`), not at a node" is the one to remember: it can edit any position, including the head, with no special case.

Three more errors that you will meet. Each is shown with the part of the real message that matters:

```rust
let head = Some(Box::new(ListNode::new(1)));
let first = head.as_ref().unwrap();
let moved = head;                              // E0505
println!("{} {:?}", first.val, moved);
```

```text
error[E0505]: cannot move out of `head` because it is borrowed
  --> src/main.rs:13:17
   |
11 |     let head = Some(Box::new(ListNode::new(1)));
   |         ---- binding `head` declared here
12 |     let first = head.as_ref().unwrap();
   |                 ---- borrow of `head` occurs here
13 |     let moved = head;
   |                 ^^^^ move out of `head` occurs here
14 |     println!("{} {:?}", first.val, moved);
   |                         --------- borrow later used here
```

```rust
let mut head = Some(Box::new(ListNode::new(1)));
let a = head.as_mut().unwrap();
let b = head.as_mut().unwrap();                // E0499
a.val = 10;
b.val = 20;
```

```text
error[E0499]: cannot borrow `head` as mutable more than once at a time
  --> src/main.rs:13:13
   |
12 |     let a = head.as_mut().unwrap();
   |             ---- first mutable borrow occurs here
13 |     let b = head.as_mut().unwrap();
   |             ^^^^ second mutable borrow occurs here
14 |     a.val = 10;
   |     ---------- first borrow later used here
```

```rust
let list = Some(Box::new(ListNode::new(1)));
let r = &list;
let n = r.unwrap();                            // E0507
```

```text
error[E0507]: cannot move out of `*r` which is behind a shared reference
    --> src/main.rs:13:13
     |
  13 |     let n = r.unwrap();
     |             ^ -------- `*r` moved due to this method call
     |             |
     |             move occurs because `*r` has type `Option<Box<ListNode>>`, which does not implement the `Copy` trait
     |
help: consider calling `.as_ref()` to borrow the value's contents
```

(The `note:` into the standard library and two other `help:` items are trimmed.) **How to read them:** E0505 says you moved a value while a reference into it was still in use: finish with `first` before moving `head`. E0499 says you took two `&mut` borrows of the same thing at once: Rust allows one writer at a time, so a pair of mutable cursors into the same list (the two-pointer trick of other languages) does not compile; section 5 shows what to do instead. The last one says `unwrap` takes `self` by value: through a reference use `as_ref()`, `as_mut()` or `as_deref()`.

## 4. Reversing and merging

**Reverse Linked List** ([LeetCode 206](https://leetcode.com/problems/reverse-linked-list/), Easy). Three variables: `prev` (the reversed part, initially `None`), `cur` (the rest) and the node being moved. For each node: detach it from the rest with `take()`, point it at `prev`, make it the new `prev`.

```rust
fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let (mut prev, mut cur) = (None, head);
    while let Some(mut node) = cur {
        cur = node.next.take();     // detach the rest first ...
        node.next = prev;           // ... then point this node backwards
        prev = Some(node);
    }
    prev
}
```

```text
== 3. reversing with take() ==
  reversed: [5, 4, 3, 2, 1]
```

**What just happened:** for `[1, 2, 3]` the loop runs three times. Round 1: `node` is 1, `cur` becomes `2 → 3`, 1 points to `prev` (`None`), `prev` is `1`. Round 2: `node` is 2, `cur` is `3`, 2 points to 1, `prev` is `2 → 1`. Round 3: 3 points to `2 → 1`, `prev` is `3 → 2 → 1`, and `cur` is `None`, so the loop ends. The order of the two lines inside the loop matters: `node.next = prev` first would destroy the only link to the rest of the list (the borrow checker would not even let you: it is a move of `node.next` out of a node you still use). Each node is touched once: O(n) time, O(1) extra space, and no node is copied.

**Merge Two Sorted Lists** ([LeetCode 21](https://leetcode.com/problems/merge-two-sorted-lists/), Easy). Use a **dummy head** (a throwaway node in front, so the first real node needs no special case) and a `tail` that is a `&mut ListNode` pointing at the last node built so far. Repeatedly **take the smaller front node** from either list and hang it on the tail.

```rust
fn merge_two_lists(a: Option<Box<ListNode>>, b: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let (mut l1, mut l2) = (a, b);
    let mut dummy = ListNode::new(0);
    let mut tail = &mut dummy;
    while let (Some(x), Some(y)) = (&l1, &l2) {
        let src = if x.val <= y.val { &mut l1 } else { &mut l2 };   // the list to take from
        let mut node = src.take().unwrap();
        *src = node.next.take();                                    // that list advances
        tail.next = Some(node);
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = l1.or(l2);          // at most one list is left: append it whole
    dummy.next
}
```

```text
== 4. merging two sorted lists ==
  merged: [1, 1, 2, 3, 4, 4, 9]
```

**What just happened:** merging `[1, 2, 4]` and `[1, 3, 4, 9]` produced the sorted union. The borrows `x` and `y` in the `while let` end after the `if`, so `&mut l1` / `&mut l2` are free to use (the compiler tracks the last use). `src.take()` removes the node from its list, `*src = node.next.take()` puts the rest back, and `tail.next = Some(node)` links it. When one list runs out the other, already sorted, is attached in one move with `l1.or(l2)`. No node is copied: O(n + m) time, O(1) extra space. A recursive version exists, but it uses O(n) stack, which section 6 explains is risky in Rust.

## 5. Fast and slow pointers, and why one pass is hard

In Python the "two pointers at different speeds" trick finds the middle of a list in one pass: when the fast pointer (two steps at a time) reaches the end, the slow one is in the middle. With ownership there is a catch: the fast pointer and the slow pointer both point *into* the list, and to **modify** the list through one of them you need `&mut`, which cannot coexist with the other pointer's borrow (E0499 above).

Two ways out, both used in the exercises:

1. **Read-only fast pointer, owned slow pointer** (Middle of the Linked List, [LeetCode 876](https://leetcode.com/problems/middle-of-the-linked-list/), Easy). The fast pointer uses shared references and only counts how many steps the slow pointer would take; afterwards you move that many nodes by taking ownership.

```rust
fn middle_index(head: &Option<Box<ListNode>>) -> usize {
    let (mut fast, mut steps) = (head.as_ref(), 0);
    while let Some(f) = fast {
        match f.next.as_ref() {
            Some(n) => { fast = n.next.as_ref(); steps += 1; }   // fast moves 2 nodes, slow would move 1
            None => break,
        }
    }
    steps
}
```

```text
== 5. fast and slow pointers ==
  [1, 2, 3, 4, 5]: middle index = 2, value = 3
  [1, 2, 3, 4, 5, 6]: middle index = 3, value = 4
  [9]: middle index = 0, value = 9
```

**What just happened:** for five nodes the fast pointer jumps 0 → 2 → 4 and the slow pointer would have made 2 moves: index 2, the value 3. For six nodes it jumps 0 → 2 → 4 → past the end, giving 3 slow moves: index 3, the **second** middle (LeetCode asks for it). `f.next.as_ref()` turns `&Option<Box<…>>` into an `Option<&Box<…>>` without moving anything.

2. **Count first, then walk** (Remove Nth Node From End of List, [LeetCode 19](https://leetcode.com/problems/remove-nth-node-from-end-of-list/), Medium). The textbook one-pass solution keeps two cursors `n` apart; in safe Rust, take two passes: count the length, then walk a single `&mut` cursor to the node *before* the one to delete. A **dummy head** makes removing the real head uniform.

```rust
fn remove_nth_from_end(head: Option<Box<ListNode>>, n: usize) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode { val: 0, next: head });
    let mut len = 0;
    let mut cur = &dummy.next;
    while let Some(node) = cur { len += 1; cur = &node.next; }      // pass 1: count (shared)
    let mut before = &mut dummy;
    for _ in 0..len - n { before = before.next.as_mut().unwrap(); } // pass 2: walk (exclusive)
    let removed = before.next.take();
    before.next = removed.and_then(|node| node.next);                // unlink it
    dummy.next
}
```

```text
== 6. removing the n-th node from the end, and appending at the tail ==
  remove 2nd from end of [1,2,3,4,5]: [1, 2, 3, 5]
  remove 5th from end (the head):    [2, 3, 4, 5]
  push_back 10, 20, 30: [10, 20, 30]
```

**What just happened:** with five nodes, "2nd from the end" is the node 4, so `before` walks `len - n = 3` steps from the dummy to reach node 3, takes its `next` (node 4) and re-attaches node 4's successor. Removing the 5th from the end walks 0 steps: `before` *is* the dummy, so the head disappears with no special case. The shared pass is finished before the exclusive pass starts, so the borrows never overlap. Two passes are still O(n) overall. (Linked List Cycle, another famous fast/slow problem, cannot even be posed with `Box` nodes: a `Box` list has no cycles.)

## 6. Dropping a long list: the hidden recursion

When a `Box<ListNode>` is dropped, Rust drops its fields, which includes the next `Box`, which drops *its* fields, and so on: **one nested call per node**. For a very long list that is a stack overflow. This program only builds a list of a million nodes and lets it go out of scope:

```rust
let mut head: Option<Box<ListNode>> = None;
for v in 0..1_000_000 {
    head = Some(Box::new(ListNode { val: v, next: head }));
}
println!("built a list of 1,000,000 nodes");
```

```text
built a list of 1,000,000 nodes

thread 'main' (91783) has overflowed its stack
fatal runtime error: stack overflow, aborting
```

(The thread id changes between runs; the exact node count that breaks depends on the stack size, 8 MiB for the main thread on most Linux systems.) **What just happened:** the building loop is fine (it is iterative), and the crash comes at the closing brace, where the recursive drop runs. The cure is to take the nodes apart in a loop: each iteration detaches one node, so its drop has nothing left to recurse into.

```rust
fn drop_iteratively(head: Option<Box<ListNode>>) {
    let mut cur = head;
    while let Some(mut node) = cur {
        cur = node.next.take();        // `node` is dropped here with next = None
    }
}
```

```text
== 7. dropping a very long list ==
  dropped 1,000,000 nodes iteratively, no stack overflow
```

LeetCode's lists are short enough that the default drop is fine. When you write **your own** list type, implement `Drop` for the wrapper with this loop. The same warning applies to **recursive algorithms** on lists and trees: depth `n` means `n` stack frames; prefer loops.

## 7. `std::collections::LinkedList`

The standard library has a **doubly linked list**, `LinkedList<T>`. You get O(1) `push_front`, `push_back`, `pop_front`, `pop_back`, `append` (join two lists) and `split_off`, plus iteration in both directions.

```rust
let mut ll: LinkedList<i32> = LinkedList::new();
ll.push_back(2);
ll.push_back(3);
ll.push_front(1);
let mut tail = ll.split_off(1);
ll.append(&mut tail);
```

```text
== 8. std::collections::LinkedList ==
  list = [1, 2, 3], front = Some(1), back = Some(3), len = 3
  split_off(1): head part = [1], tail part = [2, 3]
  append back: [1, 2, 3] (other list now empty: true)
  pop_front = Some(1), pop_back = Some(3)
```

**What just happened:** pushing at both ends built `[1, 2, 3]`; `split_off(1)` cut it at index 1 into `[1]` and `[2, 3]`; `append` glued them back and left the second list empty. Notice that `split_off(1)` has to **walk** to index 1 (the docs say O(n) in the worst case), because there is no way to jump to a node.

So why does DSA code almost never use it?

- **It cannot do what makes linked lists interesting.** Insert or remove in the middle in O(1) needs a *cursor* at that spot. `std`'s cursor API (`cursor_front_mut` and friends) is **still unstable** (as of Rust 1.99 it needs a nightly compiler: the stable compiler answers `error[E0658]: use of unstable library feature 'linked_list_cursors'`). Without it, the middle of a `LinkedList` is only reachable by iterating, which is O(n).
- **It is slower than `Vec` and `VecDeque` for nearly everything**: one allocation per node, poor cache locality. The std docs themselves recommend `Vec` or `VecDeque` in almost all cases.
- **LeetCode's problems give you `ListNode`**, not `LinkedList`; the singly linked `Option<Box<…>>` is what you practise.

Use `LinkedList` when you genuinely need O(1) `append`/`split_off` of whole lists, or just to learn; use a `VecDeque` for queues.

## 8. Doubly linked lists: `Rc<RefCell<…>>` and `Weak`, or an arena

A doubly linked list gives every node a `prev` as well as a `next`, so each interior node is pointed at by **two** neighbours. `Box` allows one owner, so you need shared ownership. Two approaches:

**A. `Rc<RefCell<Node>>` with `Weak` back-pointers** (see lesson 06 of the intermediate section). `Rc` lets several owners share a node, `RefCell` lets you mutate it through a shared handle (the borrow rules are checked at run time and a violation **panics**), and the `prev` link is a `Weak` so that two neighbours do not own each other: a strong cycle would never be freed.

```rust
struct DNode {
    val: i32,
    next: Option<Rc<RefCell<DNode>>>,
    prev: Option<Weak<RefCell<DNode>>>,     // Weak: does not keep the node alive, breaks the cycle
}
```

```text
== 9. a doubly linked list with Rc, RefCell and Weak ==
  forward = [1, 2, 3], backward = [3, 2, 1]
  middle node: strong = 2, weak = 1
```

**What just happened:** after three `push_back`s the list reads `[1, 2, 3]` from the head and `[3, 2, 1]` from the tail (following `Weak::upgrade` at each step, which returns `None` if the node is gone). The middle node has `strong = 2`: its predecessor's `next` field and our own temporary handle `second`; and `weak = 1`: its successor's `prev`. The cost of this design is visible in the code: `.borrow()`, `.borrow_mut()`, `Rc::clone`, `Rc::downgrade` and `upgrade` all over the place, a reference count per node, and a possible run-time panic if you hold a `borrow_mut` while another `borrow` is live.

**B. An index arena** (the default choice for DSA in Rust). Keep all nodes in one `Vec<Node>` and let each node store **indices** (`usize`) of its neighbours instead of pointers. An index is plain `Copy` data: no ownership, no lifetimes, no `RefCell`. Removing a node means re-pointing two indices (its slot stays in the `Vec`, to be reused). The price is that a stale index is not caught by the compiler; you must keep the structure consistent.

| | `Rc<RefCell<…>>` + `Weak` | index arena |
|---|---|---|
| ownership | reference counting | the `Vec` owns everything |
| mutation | `RefCell`, checked at run time (can panic) | ordinary `&mut self`, checked at compile time |
| allocations | one per node | one `Vec` (amortised) |
| speed | slower: counts and borrow flags | fast: contiguous memory |
| dangling links | `Weak::upgrade` returns `None` | a stale index silently points at a reused slot |
| code size | noisy | compact |

## 9. LRU cache: a `HashMap` and an arena-based list

An **LRU cache** (least recently used) holds at most `capacity` entries. `get(key)` returns the value and marks the key as most recently used; `put(key, value)` inserts or updates, and when the cache is full it first **evicts the least recently used** key. Both must run in O(1). This is [LeetCode 146](https://leetcode.com/problems/lru-cache/) (Medium), and a classic interview question.

The design combines two structures:

- a **`HashMap<key, slot>`** finds an entry's slot in O(1);
- a **doubly linked list** keeps the entries in recency order: the most recent next to the head, the least recent next to the tail. Moving an entry to the front and removing the last entry are both O(1) pointer changes, if you hold the node.

```mermaid
flowchart LR
    H["HEAD (sentinel)"] <--> A["slot 3: key 3"] <--> B["slot 2: key 1"] <--> T["TAIL (sentinel)"]
    M["HashMap: key to slot"] -.-> A
    M -.-> B
```

Two **sentinel** nodes (slots 0 and 1: `HEAD` and `TAIL`, holding no data) mean that insert and unlink never meet a `None` or an edge case. The list is the arena from section 8: `nodes: Vec<Node>` where `Node { key, val, prev, next }` and the links are `usize` indices. No pointers, no `Rc`, no `RefCell`.

```rust
const HEAD: usize = 0;   // sentinel before the most recently used node
const TAIL: usize = 1;   // sentinel after the least recently used node

fn unlink(&mut self, i: usize) {                 // detach slot i
    let (prev, next) = (self.nodes[i].prev, self.nodes[i].next);
    self.nodes[prev].next = next;
    self.nodes[next].prev = prev;
}
fn push_front(&mut self, i: usize) {             // make slot i the most recently used
    let first = self.nodes[HEAD].next;
    self.nodes[i].prev = HEAD;   self.nodes[i].next = first;
    self.nodes[HEAD].next = i;   self.nodes[first].prev = i;
}
```

```text
== 10. an LRU cache: HashMap + index arena ==
  after put 1, put 2:          [(2, 20), (1, 10)]
  get(1) = Some(10)                  [(1, 10), (2, 20)]
  put 3 evicts key 2:          [(3, 30), (1, 10)]
  get(2) = None
  put 1 again updates in place: [(1, 11), (3, 30)]
  arena holds 4 slots (2 sentinels + 2 entries)
```

**What just happened:** with capacity 2, after `put 1` and `put 2` the order is most-recent first: `[2, 1]`. `get(1)` returned its value **and** moved key 1 to the front: `[1, 2]`. `put 3` found the cache full, so it evicted the last entry (key 2, the least recently used) and **reused its slot** for key 3: `[3, 1]`. That is why `get(2)` is now `None`. `put 1` again found the key, updated the value in place and moved it to the front. The arena never grew past four slots: two sentinels plus two entries, because eviction recycles the slot instead of allocating. Every operation is a `HashMap` lookup plus a few index writes: O(1). The updates in `get` and `put` first `unlink` and then `push_front`, so the invariants (every live slot is in the list exactly once, and the map points at exactly the live slots) hold after every call; Exercise 6 asks you to build it.

## Visualize it

```text
Reversing 1 -> 2 -> 3 with take()           (prev = reversed part, cur = the rest)

start:    prev = None          cur = 1 -> 2 -> 3
round 1:  node = 1             cur = node.next.take()  = 2 -> 3     node.next = prev (None)    prev = 1
round 2:  node = 2             cur = node.next.take()  = 3          node.next = prev (1)       prev = 2 -> 1
round 3:  node = 3             cur = node.next.take()  = None       node.next = prev (2 -> 1)  prev = 3 -> 2 -> 1
end:      cur is None, return prev = 3 -> 2 -> 1

The LRU arena after: put 1, put 2, get 1, put 3   (capacity 2)

 slot:   0 HEAD     1 TAIL     2            3
 key:     -          -         1            3        (slot 3 was key 2's slot: recycled on eviction)
 val:     -          -         10           30
 prev:    -          2         3            0
 next:    3          -         1            2          (1 is the TAIL sentinel)

 HEAD(0) -> slot 3 (key 3) -> slot 2 (key 1) -> TAIL(1)        map: {1 -> 2, 3 -> 3}
```

**Reading the plot:** in the first block every round performs the same three moves, and the only thing that changes is which node is "the node" (a single owner at any moment: the loop variable). In the second block there are no pointers at all: following `next` from `HEAD` visits slot 3, then slot 2, then `TAIL`, which is the most-to-least-recent order, and the `HashMap` jumps straight to any slot. The slot that held evicted key 2 now holds key 3: reusing it is what keeps the arena small.

## Common mistakes

- **Writing `next: Option<ListNode>`.** E0072: infinite size. The `Box` is the indirection; do not drop it.
- **Matching on a `&mut Option<Box<…>>` and moving `node.next` out.** E0507/E0506. Use `slot.take()` and put the rest back, or `std::mem::replace`.
- **Taking the compiler's `.clone()` hint.** It copies the entire rest of the list at each step: O(n²) and no longer an in-place algorithm. Use `take()`, `as_ref()` or `as_mut()`.
- **Holding `&mut` cursors at two places of the same list.** E0499. Count first and walk with one cursor, or split the problem into a shared pass and an exclusive pass.
- **A `while let Some(node) = cur.as_mut()` loop followed by an assignment to `*cur`.** E0506 in current Rust. Test with `is_some()` and advance with a fresh `&mut`.
- **Re-linking in the wrong order.** `node.next = prev` before `node.next.take()` loses the rest of the list. Detach first, then re-point.
- **Forgetting the dummy head.** Without it, deleting or inserting at the head needs a special case that is easy to get wrong.
- **Recursion over long lists.** Both algorithms and the default `Drop` use one stack frame per node. Use loops, and an iterative `Drop` for your own list types.
- **`Rc` strong cycles.** A `prev` that is an `Rc` keeps both neighbours alive forever: a leak. Use `Weak` for back-pointers.
- **A stale arena index.** After you recycle a slot, any copy of its old index points at different data. Remove the key from the map and unlink before reusing.
- **`unwrap()` on `as_mut()` inside a loop without checking.** An empty list panics. Check `is_some()` first or use `while let`.

## Interview corner

**Q1. Why is `Option<Box<ListNode>>` used instead of `Option<ListNode>`?**

<details><summary>Answer</summary>

A node that contains an `Option<ListNode>` directly would have infinite size (E0072). `Box` is a pointer to a heap allocation, so the node has a fixed size, and it also expresses ownership: the previous node owns the next one, so the head owns the whole list. `Option` supplies the end of the list. A list built this way can never contain a cycle.
</details>

**Q2. Explain `take()` and why linked-list code uses it so much.**

<details><summary>Answer</summary>

`Option::take(&mut self)` moves the value out of an `Option` and leaves `None` in its place. Rust does not allow moving a value out of a borrowed location and leaving a hole, so `take()` is how you detach a node or the rest of a list through a `&mut` reference. Examples: `cur = node.next.take()` in reversal and `let node = slot.take()` in pop and merge.
</details>

**Q3. Reverse a singly linked list in place. Complexity?**

<details><summary>Answer</summary>

Keep `prev` (initially `None`) and `cur` (the head). For each node: `let next = node.next.take(); node.next = prev; prev = Some(node); cur = next;`. When `cur` is `None` return `prev`. O(n) time, O(1) extra space, no copying of nodes. A recursive version works but uses O(n) stack.
</details>

**Q4. How do you find the middle of a list, and how does ownership change the classic fast/slow solution?**

<details><summary>Answer</summary>

Move a fast pointer two nodes per step and a slow pointer one; when fast reaches the end, slow is in the middle. In Rust two cursors into one list cannot both be `&mut` (E0499), so use shared references for the fast pointer to count the slow pointer's steps (or just the length), then move that many nodes with an owned or `&mut` cursor. Still O(n) time with two passes in the worst case, O(1) space.
</details>

**Q5. What is a dummy (sentinel) head and why use one?**

<details><summary>Answer</summary>

A throwaway node placed before the real head so that every real node, including the first, has a predecessor. Operations such as "remove the n-th from the end", "merge" and "partition" then need no special case for the head, and `dummy.next` is the result at the end. In Rust it also gives you a stable place to hang a `&mut` tail cursor.
</details>

**Q6. Design an LRU cache with O(1) `get` and `put`.**

<details><summary>Answer</summary>

A hash map from key to node, plus a doubly linked list ordered by recency. `get`: look up the node, move it to the front, return its value. `put`: if the key exists update and move to the front; otherwise, if full, remove the node at the back (and its map entry), then insert the new node at the front and add it to the map. In Rust, store the list as a `Vec` of nodes with `usize` `prev`/`next` indices (an arena) and use two sentinel nodes, which avoids `Rc<RefCell<…>>`. Everything is O(1).
</details>

**Q7. Why is a doubly linked list awkward in Rust, and what are the alternatives?**

<details><summary>Answer</summary>

Each interior node is referenced by two neighbours but Rust wants one owner. Options: `Rc<RefCell<Node>>` with `Weak` for the back-pointer (shared ownership, run-time borrow checks, a count per node), an index arena (a `Vec` of nodes linked by indices; fastest and simplest), `unsafe` raw pointers (what `std::collections::LinkedList` uses internally), or avoid the list entirely with a `VecDeque`. In DSA code the arena is the usual answer.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_linked_lists.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_linked_lists` (from `09-rust/code`) until all eight tests pass. Reference solutions: `09-rust/code/solutions/src/ds_linked_lists.rs`. The module defines LeetCode's `ListNode` (with its private `new`) and the helpers `from_vec` and `to_vec`; the tests build lists with them. Everything uses only `std`.

### Exercise 1 — Reverse Linked List (easy)

`Solution::reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>>` ([LeetCode 206](https://leetcode.com/problems/reverse-linked-list/), Easy). Iteratively, in place.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let (mut prev, mut cur) = (None, head);
        while let Some(mut node) = cur {
            cur = node.next.take(); // detach the rest first ...
            node.next = prev; // ... then point this node backwards
            prev = Some(node);
        }
        prev
    }
}
```
`take()` detaches the rest before the node is re-pointed; `prev` accumulates the reversed list. O(n) time, O(1) space.
</details>

### Exercise 2 — Merge Two Sorted Lists (easy)

`Solution::merge_two_lists(list1, list2) -> Option<Box<ListNode>>` ([LeetCode 21](https://leetcode.com/problems/merge-two-sorted-lists/), Easy): splice the nodes of two sorted lists into one sorted list.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut l1, mut l2) = (list1, list2);
        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;
        while let (Some(a), Some(b)) = (&l1, &l2) {
            let src = if a.val <= b.val { &mut l1 } else { &mut l2 };
            let mut node = src.take().unwrap();
            *src = node.next.take(); // the source list advances
            tail.next = Some(node);
            tail = tail.next.as_mut().unwrap();
        }
        tail.next = l1.or(l2); // at most one of them is left: append it whole
        dummy.next
    }
}
```
A dummy head plus a `&mut` tail; the smaller front node is taken from its list (`take`, then `*src = node.next.take()`), appended, and the tail moves onto it. The leftover list is appended whole with `l1.or(l2)`. The tuple `(&l1, &l2)` in the `while let` borrows only for the comparison.
</details>

### Exercise 3 — Middle of the Linked List (easy)

`Solution::middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>>` ([LeetCode 876](https://leetcode.com/problems/middle-of-the-linked-list/), Easy): return the node in the middle; for an even length, the second of the two middle nodes.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // Fast pointer: shared references only, two nodes per step. `steps` counts the slow pointer's moves.
        let (mut fast, mut steps) = (head.as_ref(), 0);
        while let Some(f) = fast {
            match f.next.as_ref() {
                Some(n) => {
                    fast = n.next.as_ref();
                    steps += 1;
                }
                None => break,
            }
        }
        // Slow pointer: now move `steps` nodes forward by taking ownership.
        let mut cur = head;
        for _ in 0..steps {
            cur = cur.unwrap().next;
        }
        cur
    }
}
```
The fast pointer is a shared reference that jumps two nodes at a time while `steps` counts the slow pointer's moves; then `steps` nodes are skipped by taking ownership (`cur = cur.unwrap().next`), and the rest of the list is returned as is.
</details>

### Exercise 4 — Remove Nth Node From End of List (medium)

`Solution::remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>>` ([LeetCode 19](https://leetcode.com/problems/remove-nth-node-from-end-of-list/), Medium): remove the n-th node from the end (`1 <= n <=` the length) and return the head.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode { val: 0, next: head });
        let mut len = 0;
        let mut cur = &dummy.next;
        while let Some(node) = cur {
            len += 1;
            cur = &node.next;
        }
        // Walk to the node just before the one to remove (the dummy when removing the head).
        let mut before = &mut dummy;
        for _ in 0..len - n as usize {
            before = before.next.as_mut().unwrap();
        }
        let removed = before.next.take();
        before.next = removed.and_then(|node| node.next);
        dummy.next
    }
}
```
Pass 1 counts with a shared cursor, pass 2 walks an exclusive cursor `len - n` steps from the dummy to the node before the one to delete, and one `take()` plus `and_then(|node| node.next)` unlinks it. Because the dummy sits in front, removing the head needs no extra code.
</details>

### Exercise 5 — Add Two Numbers (medium)

`Solution::add_two_numbers(l1, l2) -> Option<Box<ListNode>>` ([LeetCode 2](https://leetcode.com/problems/add-two-numbers/), Medium): each list stores a non-negative integer one digit per node, least significant digit first; return their sum in the same form.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut a, mut b, mut carry) = (l1, l2, 0);
        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;
        while a.is_some() || b.is_some() || carry > 0 {
            let mut sum = carry;
            if let Some(node) = a {
                sum += node.val;
                a = node.next;
            }
            if let Some(node) = b {
                sum += node.val;
                b = node.next;
            }
            carry = sum / 10;
            tail.next = Some(Box::new(ListNode::new(sum % 10)));
            tail = tail.next.as_mut().unwrap();
        }
        dummy.next
    }
}
```
Walk both lists by **taking ownership** of each node (`a = node.next`), add the digits and the carry, append a new node with `sum % 10`, and continue while either list or the carry remains. The `&mut` tail moves onto each node just appended. The extra trailing node (like `[0, 0, 0, 0, 1]` for `9999 + 1`) comes from the `carry > 0` condition.
</details>

### Exercise 6 — LRU Cache (medium)

`LRUCache` ([LeetCode 146](https://leetcode.com/problems/lru-cache/), Medium): `new(capacity)`, `get(key) -> i32` (the value, or `-1`) and `put(key, value)`, both O(1). The stub already contains the sentinel constants, the `Node` type and the two list helpers `unlink` and `push_front`; implement `new`, `get` and `put` with a `HashMap<i32, usize>` from key to arena slot. The helper `keys_by_recency` (not part of LeetCode) lets the tests check the order.

<details><summary>Solution</summary>

```rust
/// LeetCode 146 — LRU Cache: a `HashMap` from key to slot, and a doubly linked list of slots in a `Vec`.
pub struct LRUCache {
    cap: usize,
    map: HashMap<i32, usize>,
    nodes: Vec<Node>, // slots 0 and 1 are the sentinels; links are indices, not pointers
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        let sentinel = |prev, next| Node {
            key: 0,
            val: 0,
            prev,
            next,
        };
        LRUCache {
            cap: capacity as usize,
            map: HashMap::new(),
            nodes: vec![sentinel(HEAD, TAIL), sentinel(HEAD, TAIL)],
        }
    }

    /// Detach slot `i` from the list.
    fn unlink(&mut self, i: usize) {
        let (prev, next) = (self.nodes[i].prev, self.nodes[i].next);
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
    }

    /// Insert slot `i` right after the head sentinel: it becomes the most recently used.
    fn push_front(&mut self, i: usize) {
        let first = self.nodes[HEAD].next;
        self.nodes[i].prev = HEAD;
        self.nodes[i].next = first;
        self.nodes[HEAD].next = i;
        self.nodes[first].prev = i;
    }

    pub fn get(&mut self, key: i32) -> i32 {
        match self.map.get(&key) {
            Some(&i) => {
                self.unlink(i);
                self.push_front(i); // a read makes it the most recently used
                self.nodes[i].val
            }
            None => -1,
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.cap == 0 {
            return;
        }
        if let Some(&i) = self.map.get(&key) {
            self.nodes[i].val = value;
            self.unlink(i);
            self.push_front(i);
            return;
        }
        let i = if self.map.len() == self.cap {
            // Full: recycle the slot of the least recently used node.
            let last = self.nodes[TAIL].prev;
            self.unlink(last);
            self.map.remove(&self.nodes[last].key);
            self.nodes[last].key = key;
            self.nodes[last].val = value;
            last
        } else {
            self.nodes.push(Node {
                key,
                val: value,
                prev: HEAD,
                next: TAIL,
            });
            self.nodes.len() - 1
        };
        self.map.insert(key, i);
        self.push_front(i);
    }

    /// Not part of LeetCode: the keys from most to least recently used (used by the tests).
    pub fn keys_by_recency(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut i = self.nodes[HEAD].next;
        while i != TAIL {
            out.push(self.nodes[i].key);
            i = self.nodes[i].next;
        }
        out
    }
}
```
`get` unlinks and re-inserts the slot at the front. `put` updates an existing key in place, otherwise either recycles the least recently used slot when the map is full (unlink the slot before the tail sentinel, remove its old key from the map, overwrite key and value) or pushes a new slot; then it registers the key and pushes the slot to the front. A capacity of 0 is handled explicitly so that eviction never tries to recycle a sentinel. The `HashMap` and the arena always describe the same set of keys.
</details>

## Recap

- LeetCode's list is `Option<Box<ListNode>>`: `Box` gives a fixed size and a single owner, `Option` gives the end. A `Box` list can never have a cycle.
- Think in three kinds of cursor: `&Option<Box<…>>` to read, `&mut Option<Box<…>>` to edit any position (a pointer to a *slot*), and ownership (`cur = node.next`) to consume.
- `take()` detaches a node or the rest of a list through a mutable reference; `as_ref()`, `as_mut()` and `as_deref()` borrow instead of moving. Never accept the `.clone()` hint.
- A dummy head removes the head special case; detach first and re-link second.
- Two simultaneous `&mut` cursors do not compile: count first, or use a shared pass followed by an exclusive pass.
- Long lists drop recursively and can overflow the stack: loop in your own `Drop`.
- `std::collections::LinkedList` has no stable cursors and is rarely the right tool; use `VecDeque` for queues.
- Doubly linked structures: `Rc<RefCell<…>>` with `Weak`, or (preferred) an index arena. An LRU cache is a `HashMap` plus an arena list with two sentinels, O(1) per operation.

## Go deeper

- [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — the free book that builds stacks and deques in Rust several ways, including the `unsafe` queue.
- [std docs — Option::take](https://doc.rust-lang.org/std/option/enum.Option.html#method.take) — the method behind every list manipulation here, with its sibling `replace`.
- [std docs — std::collections::LinkedList](https://doc.rust-lang.org/std/collections/struct.LinkedList.html) — the API and the note that `Vec` or `VecDeque` are generally better.
- [The Rust Programming Language — Using `Box<T>` to point to data on the heap](https://doc.rust-lang.org/book/ch15-01-box.html) — why recursive types need a `Box` (the `cons` list example).
- [The Rust Programming Language — Reference cycles can leak memory](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) — `Rc`, `Weak` and why back-pointers must be weak.
- [Rust compiler error index — E0072](https://doc.rust-lang.org/error_codes/E0072.html) — the recursive-type error that starts every linked-list tutorial.
- LeetCode, practise in this order: [Reverse Linked List](https://leetcode.com/problems/reverse-linked-list/) (Easy) · [Merge Two Sorted Lists](https://leetcode.com/problems/merge-two-sorted-lists/) (Easy) · [Middle of the Linked List](https://leetcode.com/problems/middle-of-the-linked-list/) (Easy) · [Remove Nth Node From End of List](https://leetcode.com/problems/remove-nth-node-from-end-of-list/) (Medium) · [Add Two Numbers](https://leetcode.com/problems/add-two-numbers/) (Medium) · [LRU Cache](https://leetcode.com/problems/lru-cache/) (Medium).

**Next:** [lesson 10 — Trees in Rust](10_trees_in_rust.md).
