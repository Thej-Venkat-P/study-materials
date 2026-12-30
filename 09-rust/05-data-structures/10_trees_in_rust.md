# Trees in Rust — LeetCode's `TreeNode`, traversals, BSTs, arenas and tries

**09 · Rust › Data structures · Lesson 10** · ~90 min · Level: Core · Prerequisites: [Lesson 09 — Linked lists in Rust](09_linked_lists_in_rust.md), [Lesson 07 — Stacks, queues and deques](07_stacks_queues_and_deques.md), [Lesson 05 — HashMap and HashSet internals](05_hashmap_and_hashset_internals.md), [Lesson 06 — Smart pointers and interior mutability](../02-intermediate/06_smart_pointers_and_interior_mutability.md), [Lesson 05 — Iterators](../02-intermediate/05_iterators.md) · updated: 2026-11-22

> **Run the example:** `cargo run -p examples --bin d10_trees_in_rust` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises ds_trees` · solutions in `code/solutions/src/ds_trees.rs` (`cargo test -p solutions`)
> **Toolchain used for the outputs and errors below:** `rustc 1.99.1 (2026-10-13)`, as of November 2026.

## What you'll learn

- Write LeetCode's exact `TreeNode` (`Option<Rc<RefCell<TreeNode>>>`), build one from LeetCode's level-order array notation and read it back.
- Traverse a tree in preorder, inorder, postorder and level order, both recursively and with an explicit stack or queue.
- Implement BST insert, search and validate, and explain why checking a node against its parent alone is wrong.
- Choose between three tree representations: `Rc<RefCell<…>>` (what the judge hands you), owned `Box` children, and an arena (`Vec<Node>` plus indices).
- Build a trie with array children and with `HashMap` children, and say when each wins.
- Read the errors that tree code produces (E0507 on a `Ref`, E0594 on an `Rc`, E0499 on two elements of a `Vec`, a `RefCell` panic) and fix them.

## Big picture

A **tree** is a linked structure where every node has at most one parent and some number of children. A **binary tree** allows at most two children, called left and right. If the left subtree holds only smaller values and the right subtree only larger ones (the **binary search tree**, BST), searching is a walk from the root: go left or right at each node, O(height) steps. Trees also model file systems, expression parsers, the DOM, and the recursion tree of every divide-and-conquer algorithm. Tries (prefix trees) store words letter by letter. About a fifth of LeetCode is trees, so this lesson is the one to be fluent in.

[Lesson 09](09_linked_lists_in_rust.md) showed that linked structures fight Rust's ownership. A tree is friendlier than a list, because ownership already flows downward: a parent owns its children. The trouble starts when the judge gives you `Rc<RefCell<TreeNode>>`, a shared and run-time-checked pointer, for a structure that does not need sharing.

| Representation | Where you meet it | Cost per node | Mutation | Use it for |
|---|---|---|---|---|
| `Option<Rc<RefCell<TreeNode>>>` | LeetCode's signatures | pointer + two counters + borrow flag, one allocation | `borrow_mut()`, checked at run time | submitting solutions |
| `Option<Box<Node>>` children | your own tree, single owner | one allocation | plain `&mut`, checked at compile time | BSTs, tries, anything top-down |
| `Vec<Node>` + `usize` indices (arena) | your own tree, parent links needed | no allocation per node | plain `&mut` on the `Vec` | graphs, parent pointers, big trees |

| Operation (balanced BST of n nodes) | cost | unbalanced worst case |
|---|---|---|
| search, insert | O(log n) | O(n) (a sorted insert order builds a chain) |
| any traversal | O(n) time | recursion depth up to n |
| level order | O(n) time, O(width) queue | |
| trie insert or lookup of a word of length L | O(L) | independent of the number of words |

## From Python

```python
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def inorder(node, out):
    if node:
        inorder(node.left, out)
        out.append(node.val)
        inorder(node.right, out)
```

| Python | Rust |
|---|---|
| `TreeNode(5)` | `TreeNode::new(5)` |
| `node.left = child` (two names for one node) | `node.left = Some(Rc::clone(&child))` (a second owner, counted) |
| `node.val` | `node.borrow().val` (a run-time-checked read) |
| `node.val = 7` | `node.borrow_mut().val = 7` (panics if a `borrow()` is alive) |
| `if node:` | `if let Some(rc) = node {` |
| `collections.deque` for BFS | `VecDeque` ([lesson 07](07_stacks_queues_and_deques.md)) |
| recursion limit 1000 (`RecursionError`) | no counter: the thread stack simply runs out, and the process aborts (the main thread's stack is set by the OS, usually 8 MiB on Linux via `ulimit -s`; threads Rust spawns get 2 MiB by default) |
| a tree of `dict`s | `HashMap<char, Node>` children |

The mental-model shifts:

1. **Sharing is explicit.** In Python every node reference is shared for free. In Rust, `Rc` is the price of sharing and `RefCell` the price of mutating through a shared pointer. Your own trees need neither.
2. **A parent owns its children.** With `Box` children the tree is a plain value: cloned by `.clone()`, dropped by going out of scope, mutated through `&mut`.
3. **Indices replace pointers.** An arena stores nodes in a `Vec` and links them with `usize`. Parent links, which need `Weak` in an `Rc` tree, become one more `Option<usize>` field.
4. **Deep recursion is a crash, not an exception.** Python raises `RecursionError` near 1000 frames; Rust code recurses much deeper, but a degenerate tree of a few hundred thousand nodes can still overflow the stack. Use an explicit stack when depth is unbounded.

## 1. LeetCode's `TreeNode`

LeetCode gives Rust solutions this definition (as of November 2026; it sits in a comment in the code editor):

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode { val, left: None, right: None }
    }
}
```

Read the type from the inside out. `TreeNode` is the data. `RefCell<TreeNode>` lets code **mutate** it through a shared reference, checking the borrowing rules at run time instead of compile time. `Rc<…>` (reference counted) lets several owners hold the same node. `Option<…>` is "a child or no child". Why did LeetCode choose `Rc<RefCell<…>>`? Because its test harness builds the tree from your input array and some problems hand the same node to several places; it picked the most permissive type. (See [lesson 06 of the intermediate section](../02-intermediate/06_smart_pointers_and_interior_mutability.md) for `Rc` and `RefCell` in depth.)

Tests need a way to build a tree. LeetCode writes trees in **level-order array notation**: `[3,9,20,null,null,15,7]` means "root 3; its children 9 and 20; then 9's children (both null) and 20's children 15 and 7". This helper parses that notation (`None` is `null`) so you can test locally the way the judge would:

```rust
fn from_level_order(values: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
    let first = (*values.first()?)?;                 // empty input or a null root: no tree
    let root = Rc::new(RefCell::new(TreeNode::new(first)));
    let mut queue = VecDeque::from([Rc::clone(&root)]);
    let mut i = 1;
    while let Some(node) = queue.pop_front() {
        if i >= values.len() { break; }
        for side in 0..2 {                           // left child, then right child
            if i >= values.len() { break; }
            if let Some(v) = values[i] {
                let child = Rc::new(RefCell::new(TreeNode::new(v)));
                if side == 0 { node.borrow_mut().left = Some(Rc::clone(&child)); }
                else         { node.borrow_mut().right = Some(Rc::clone(&child)); }
                queue.push_back(child);              // null children are skipped, not queued
            }
            i += 1;
        }
    }
    Some(root)
}
```

The helper is a BFS in disguise: the queue holds the nodes still waiting for their children, and each pops two array entries. The inverse, `to_level_order`, is in the example and the exercises file.

```rust
let small = tree("1 2");                       // "1 2" parsed into [Some(1), Some(2)]
println!("  {small:?}");
let t = tree("3 9 20 null null 15 7");
println!("  built from the array, read back: {}", show(&to_level_order(&t)));
let skew = tree("1 null 2 null 3");
println!("  a right-leaning chain:        {}", show(&to_level_order(&skew)));
println!("  size of TreeNode = {} bytes", size_of::<TreeNode>());
```

```text
== 1. LeetCode's TreeNode and a builder ==
  Some(RefCell { value: TreeNode { val: 1, left: Some(RefCell { value: TreeNode { val: 2, left: None, right: None } }), right: None } })
  built from the array, read back: [3, 9, 20, null, null, 15, 7]
  a right-leaning chain:        [1, null, 2, null, 3]
  size of TreeNode = 24 bytes
```

**What just happened:** `Debug` prints the nesting: each `Rc` prints as the `RefCell` inside it, which prints its `value`. Reading the array back reproduces the input exactly, which is the round-trip test of the helper (it trims trailing nulls, as LeetCode does). The chain `[1, null, 2, null, 3]` is a tree where every node has only a right child: **the same shape as a linked list**, and the worst case for a BST. A `TreeNode` is 24 bytes (4 for the `i32`, padding, and two 8-byte pointers); each node also lives in an `Rc` allocation with two counters, so a node costs about 40 bytes of heap.

## 2. Traversals, recursive

A traversal visits every node once. The four orders differ in **when the root is visited** relative to its subtrees (for a BST, inorder gives sorted order):

| Order | Visit | Typical use |
|---|---|---|
| preorder | root, left, right | copy a tree, serialise it |
| inorder | left, root, right | read a BST in sorted order |
| postorder | left, right, root | delete a tree, compute heights (children before parent) |
| level order | all nodes of depth 0, then depth 1, … | shortest path in an unweighted tree, "by level" questions |

Recursion mirrors the definition. Opening an `Rc<RefCell<…>>` needs `borrow()`, and the `Ref` it returns must live while you read the children:

```rust
fn inorder(node: &Option<Rc<RefCell<TreeNode>>>, out: &mut Vec<i32>) {
    if let Some(rc) = node {
        let n = rc.borrow();               // a `Ref<TreeNode>`: derefs to `&TreeNode`
        inorder(&n.left, out);
        out.push(n.val);                   // root between its subtrees
        inorder(&n.right, out);
    }
}
```

Taking the tree by **reference** (`&Option<…>`) means the recursion never touches a reference count. LeetCode's signatures take the root **by value** (`root: Option<Rc<RefCell<TreeNode>>>`), so the usual trick is to keep that public function and have it call a private helper that takes `&`, or to `clone()` the child (`n.left.clone()`, which only bumps the counter) when the recursion must call the public one itself.

```rust
let t = tree("4 2 6 1 3 5 7");
let (mut pre, mut ino, mut post) = (Vec::new(), Vec::new(), Vec::new());
preorder(&t, &mut pre);
inorder(&t, &mut ino);
postorder(&t, &mut post);
println!("  max depth = {}", max_depth(&t));
```

```text
== 2. recursive traversals ==
  preorder  [4, 2, 1, 3, 6, 5, 7]
  inorder   [1, 2, 3, 4, 5, 6, 7]
  postorder [1, 3, 2, 5, 7, 6, 4]
  max depth = 3
```

**What just happened:** the tree `[4, 2, 6, 1, 3, 5, 7]` is a perfect BST with 4 at the root. Preorder shows each root before its subtrees (4, then everything under 2, then everything under 6). **Inorder is `1..7` in sorted order**, which is the defining property of a BST. Postorder shows every node after its children, ending in the root. `max_depth` is the same recursion with a different combine step: `1 + max(depth(left), depth(right))`.

**Common first errors with this type.** Reading a child out of a `Ref` by value does not compile:

```rust
let root = Rc::new(RefCell::new(TreeNode { val: 1, left: None, right: None }));
let left = root.borrow().left;
```

```text
error[E0507]: cannot move out of dereference of `Ref<'_, TreeNode>`
  --> src/main.rs:13:16
   |
13 |     let left = root.borrow().left;
   |                ^^^^^^^^^^^^^^^^^^ move occurs because value has type `Option<Rc<RefCell<TreeNode>>>`, which does not implement the `Copy` trait
   |
help: consider borrowing here
   |
13 |     let left = &root.borrow().left;
   |                +
help: consider cloning the value if the performance cost is acceptable
   |
13 |     let left = root.borrow().left.clone();
   |                                  ++++++++
```

**How to read it:** `root.borrow()` hands out a temporary `Ref` that only *lends* the node, so you cannot move the `left` field out of it. Here the compiler's `.clone()` hint is the right one: cloning an `Option<Rc<…>>` copies **a pointer and bumps a counter**, not the subtree. (That is different from [lesson 09](09_linked_lists_in_rust.md), where cloning a `Box` list copied everything.) `&root.borrow().left` also compiles but the temporary `Ref` is dropped at the end of the statement, so you could not keep the reference.

Next, the reason the judge uses `RefCell`. With a plain `Rc` you cannot change a node at all:

```rust
let root = Rc::new(TreeNode { val: 1, left: None });
root.left = Some(Rc::new(TreeNode { val: 2, left: None }));
```

```text
error[E0594]: cannot assign to data in an `Rc`
  --> src/main.rs:10:5
   |
10 |     root.left = Some(Rc::new(TreeNode { val: 2, left: None }));
   |     ^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<TreeNode>`
```

`Rc` hands out only shared access, since many owners may exist. `RefCell` adds mutation back and moves the check to run time, where a violation is a **panic**, not a compile error:

```rust
let root = Rc::new(RefCell::new(TreeNode { val: 1 }));
let reading = root.borrow();
root.borrow_mut().val = reading.val + 1;
```

```text
thread 'main' panicked at src/main.rs:11:10:
RefCell already borrowed
```

The rule is the same as for references (many readers or one writer) but checked when the line runs. Keep each `borrow()` and `borrow_mut()` short: end the borrow (a block, or `drop`) before touching the node again.

## 3. Traversals, iterative

A recursive traversal uses the call stack to remember the way back up. An **iterative** one keeps that memory in a `Vec` you control, so depth is limited only by the heap. The pattern: a stack for the depth-first orders, a queue for level order.

```rust
fn preorder_iter(root: &Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack: Vec<Rc<RefCell<TreeNode>>> = root.iter().cloned().collect();  // 0 or 1 items
    while let Some(node) = stack.pop() {
        let n = node.borrow();
        out.push(n.val);
        if let Some(r) = &n.right { stack.push(Rc::clone(r)); }   // right first, so left pops first
        if let Some(l) = &n.left  { stack.push(Rc::clone(l)); }
    }
    out
}
```

The inorder version needs the "walk left as far as possible, remembering the way back" loop (it is exercise 1; the solution is below). **Postorder** has a neat trick: do a preorder that visits root, *right*, left, then **reverse** the output; the reverse of (root, right, left) is (left, right, root). **Level order** needs a `VecDeque` and one detail: read `queue.len()` **once** at the start of a round, because that number is the width of the current level while the loop pushes the next one.

```rust
fn level_order(root: &Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
    let mut levels = Vec::new();
    let mut queue: VecDeque<Rc<RefCell<TreeNode>>> = root.iter().cloned().collect();
    while !queue.is_empty() {
        let mut level = Vec::new();
        for _ in 0..queue.len() {                    // the range is evaluated once: this level's width
            let node = queue.pop_front().unwrap();
            let n = node.borrow();
            level.push(n.val);
            queue.extend(n.left.iter().cloned());    // an Option is an iterator of 0 or 1 items
            queue.extend(n.right.iter().cloned());
        }
        levels.push(level);
    }
    levels
}
```

```text
== 3. iterative traversals and level order ==
  preorder_iter  [4, 2, 1, 3, 6, 5, 7]
  inorder_iter   [1, 2, 3, 4, 5, 6, 7]
  postorder_iter [1, 3, 2, 5, 7, 6, 4]
  level_order    [[4], [2, 6], [1, 3, 5, 7]]
```

**What just happened:** the three iterative walks print exactly what the recursive versions printed (the example also asserts it). `level_order` groups the nodes by depth: `[4]`, then `[2, 6]`, then `[1, 3, 5, 7]`. `root.iter().cloned().collect()` is a compact way to start from "the root if there is one": an `Option` iterates zero or one time. The `Rc::clone(r)` calls only increment counters, so the iterative version does no deep copies.

## 4. A BST on the LeetCode node

The BST rule: for every node, **all** values in its left subtree are smaller and **all** values in its right subtree are larger. Search and insert follow one path from the root. Insert goes down until it finds an empty slot:

```rust
fn insert_into_bst(root: Option<Rc<RefCell<TreeNode>>>, val: i32) -> Option<Rc<RefCell<TreeNode>>> {
    let new = Rc::new(RefCell::new(TreeNode::new(val)));
    let Some(root_rc) = root else { return Some(new) };      // empty tree: the new node is the root
    let mut cur = Rc::clone(&root_rc);
    loop {
        let next = {
            let mut n = cur.borrow_mut();
            let slot = if val < n.val { &mut n.left } else { &mut n.right };
            match slot {
                Some(child) => Rc::clone(child),             // keep descending
                None => { *slot = Some(new); break; }        // found the empty slot
            }
        };                                                   // the RefMut ends here, before `cur` changes
        cur = next;
    }
    Some(root_rc)
}
```

Note the inner block: the `RefMut` guard borrows `cur`, so it must end before `cur = next`. Search is the same walk without the mutation (the example's `search_bst` returns the matching node, as LeetCode 700 asks).

**Validating a BST** is the classic trap. Checking each node against its **parent** is not enough: in `[5, 4, 6, null, null, 3, 7]` every node obeys its parent (4 < 5, 6 > 5, 3 < 6, 7 > 6), but 3 sits in the right subtree of 5, so the tree is not a BST. The right check passes **bounds** down: a node must lie strictly between the values of the nearest ancestors on each side.

```rust
fn is_bst(node: &Option<Rc<RefCell<TreeNode>>>, low: Option<i32>, high: Option<i32>) -> bool {
    match node {
        None => true,
        Some(rc) => {
            let n = rc.borrow();
            low.is_none_or(|lo| n.val > lo)            // Option::is_none_or: stable since Rust 1.82
                && high.is_none_or(|hi| n.val < hi)
                && is_bst(&n.left, low, Some(n.val))   // left subtree: everything below n.val
                && is_bst(&n.right, Some(n.val), high) // right subtree: everything above n.val
        }
    }
}
```

The bounds are `Option<i32>` rather than `i32::MIN` and `i32::MAX`, because a tree may legitimately contain those values (a known LeetCode test).

```text
== 4. BST on the LeetCode node ==
  inserted 5 3 8 1 4 7 9 -> level order [5, 3, 8, 1, 4, 7, 9]
  inorder (sorted!): [1, 3, 4, 5, 7, 8, 9]
  search 4 -> subtree [4]
  search 6 -> None
  [5,4,6,null,null,3,7]: parent-only check says true, bounds check says false
  the valid tree above: true
```

**What just happened:** seven inserts built a perfect tree; its inorder walk is sorted. Searching 4 found the leaf node (its subtree is just `[4]`); 6 is absent. The parent-only check said `true` for the broken tree, and the bounds check said `false`: precisely the bug the bounds are there to catch.

## 5. Owned trees with `Box`

When you write your own tree, drop `Rc` and `RefCell`. A node owns its children through `Option<Box<Node>>`, exactly like the list of [lesson 09](09_linked_lists_in_rust.md):

```rust
struct Node { val: i32, left: Option<Box<Node>>, right: Option<Box<Node>> }

#[derive(Default)]
struct BoxBst { root: Option<Box<Node>>, len: usize }

impl BoxBst {
    fn insert(&mut self, val: i32) -> bool {
        let mut cur = &mut self.root;                    // a cursor on a SLOT, not on a node
        while let Some(node) = cur {
            if val == node.val { return false; }         // a set: ignore duplicates
            cur = if val < node.val { &mut node.left } else { &mut node.right };
        }
        *cur = Some(Box::new(Node { val, left: None, right: None }));
        self.len += 1;
        true
    }

    fn contains(&self, val: i32) -> bool {
        let mut cur = self.root.as_deref();              // Option<&Node>
        while let Some(node) = cur {
            if val == node.val { return true; }
            cur = if val < node.val { node.left.as_deref() } else { node.right.as_deref() };
        }
        false
    }
}
```

`insert` is lesson 09's "cursor that points at a slot" idea. The cursor `cur` is a `&mut Option<Box<Node>>`; the loop walks it down to the empty slot and assigns there, so the root needs no special case. (Lesson 09 had to avoid `while let Some(node) = cur.as_mut()` followed by an assignment; matching on `cur` itself, as here, compiles in Rust 1.99.) `contains` only reads, so `as_deref()` turns `&Option<Box<Node>>` into `Option<&Node>` and the cursor is a plain shared reference.

```text
== 5. an owned tree with Box ==
  insert results (the second 30 is a duplicate): [true, true, true, true, true, true, true, false]
  len = 7, height = 3, inorder = [20, 30, 40, 50, 60, 70, 80]
  contains 60: true, contains 65: false
  size of Node = 24 bytes
```

**What just happened:** the eighth insert (a second 30) returned `false` and changed nothing, so `len` is 7. The tree has height 3 (three levels), and the inorder walk is sorted. A `Node` is 24 bytes, and a `Box` adds nothing but the allocator's header: no counters, no borrow flag. This is the shape to prefer whenever the problem lets you define the tree, such as "implement a BST", "implement a trie" or "build a tree from a traversal".

## 6. Arena trees: nodes in a `Vec`

An **arena** stores all nodes in one `Vec` and links them by index. It trades pointers for integers, and in Rust that solves three problems at once: no per-node allocation, no ownership puzzle, and **parent links for free**.

```rust
struct ANode { val: i32, left: Option<usize>, right: Option<usize>, parent: Option<usize> }

struct ArenaBst { nodes: Vec<ANode> }   // the root is nodes[0]

impl ArenaBst {
    fn depth(&self, mut i: usize) -> usize {
        let mut d = 0;
        while let Some(p) = self.nodes[i].parent { d += 1; i = p; }   // walk up: a plain loop
        d
    }
}
```

```text
== 6. an arena tree ==
  ids = [0, 1, 2, 3, 4, 5, 6]
  the node with id 4 = ANode { val: 4, left: None, right: None, parent: Some(1) }
  inorder = [1, 3, 4, 5, 7, 8, 9]
  depth of key 4 = 2, depth of key 9 = 2
  lowest common ancestor of keys 1 and 4 = key 3
  lowest common ancestor of keys 1 and 9 = key 5
  size of ANode = 56 bytes
```

**What just happened:** inserting `5 3 8 1 4 7 9` gave ids 0 to 6 in insertion order; the node of key 4 has id 4, no children, and parent `Some(1)` (the node of key 3). Walking up from a node is a `while let` on `parent`; the **lowest common ancestor** (LCA) of two nodes uses it: lift the deeper node to the same depth, then lift both until they meet. The LCA of keys 1 and 4 is 3, of 1 and 9 is the root 5. In an `Rc` tree a parent pointer must be `Weak` (otherwise two nodes own each other and leak, [lesson 09](09_linked_lists_in_rust.md) §8); here it is an integer. The node is 56 bytes because three `Option<usize>` cost 16 bytes each.

The price of an arena is that **indices are not checked by the type system**: an index is valid only for the arena that issued it, and (if you ever remove nodes) it can go stale. One more pitfall belongs here. You cannot borrow two elements of the same `Vec` mutably:

```rust
let mut nodes = vec![Node { val: 1 }, Node { val: 2 }];
let a = &mut nodes[0];
let b = &mut nodes[1];
a.val += b.val;
```

```text
error[E0499]: cannot borrow `nodes` as mutable more than once at a time
 --> src/main.rs:8:18
  |
7 |     let a = &mut nodes[0];
  |                  ----- first mutable borrow occurs here
8 |     let b = &mut nodes[1];
  |                  ^^^^^ second mutable borrow occurs here
9 |     a.val += b.val;
  |     -------------- first borrow later used here
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

**How to read it:** the compiler cannot know that index 0 and index 1 are different elements, so it treats the whole `Vec` as borrowed. Three fixes, in order of preference: **copy the value out** first (`let add = nodes[1].val; nodes[0].val += add;`, cheap for `Copy` types), **keep indices, not references** and index at the moment you need each element (this is why the arena code above never stores a `&mut ANode`), or use `split_at_mut` ([lesson 02](02_vec_and_slices_internals.md)) when you truly need two live `&mut`.

## 7. Tries: array children and `HashMap` children

A **trie** (prefix tree) stores words along paths: one edge per letter, and a flag on the node where a word ends. Looking up a word of length L costs O(L), whatever the number of words, and "does any word start with this prefix" is the same walk. Two layouts:

```rust
// (a) fixed alphabet (LeetCode 208: lowercase letters only): an array of 26 child slots
#[derive(Default)]
struct ArrayTrieNode { children: [Option<Box<ArrayTrieNode>>; 26], end: bool }

// (b) any alphabet: a map from character to child
#[derive(Default)]
struct MapTrieNode { children: HashMap<char, MapTrieNode>, end: bool }
```

Both use the same idiom to descend while creating missing nodes. For the array: `node = node.children[(b - b'a') as usize].get_or_insert_with(Default::default);`, where `Option::get_or_insert_with` fills an empty slot with `Default` and returns a `&mut` to what is inside. For the map: `node = node.children.entry(ch).or_default();`, the entry API of [lesson 05](05_hashmap_and_hashset_internals.md). The array index must be a `usize`; forgetting the cast is a very common first error:

```rust
for b in "car".bytes() {
    let i = b - b'a';
    root.children[i] = Some(Box::default());
}
```

```text
error[E0277]: the type `[Option<Box<TrieNode>>]` cannot be indexed by `u8`
   --> src/main.rs:11:23
    |
 11 |         root.children[i] = Some(Box::default());
    |                       ^ slice indices are of type `usize` or ranges of `usize`
    |
    = help: the trait `SliceIndex<[Option<Box<TrieNode>>]>` is not implemented for `u8`
    = note: required for `[Option<Box<TrieNode>>]` to implement `Index<u8>`
```

(The compiler also lists `SliceIndex` impls from the standard library, trimmed here.) The fix is `(b - b'a') as usize`; the subtraction itself is safe because the input is guaranteed lowercase (see [lesson 04](04_strings_and_bytes_for_dsa.md) for the byte arithmetic and its `u8` underflow).

```text
== 7. tries ==
  array trie: car true, ca false, card true, cat false
  size of one array-trie node = 216 bytes
  map trie, prefix "car": ["car", "card", "care", "cart"]
  map trie, prefix "na": ["naïf", "naïve"]
  map trie, prefix "x":  []
```

**What just happened:** `ca` is a prefix of stored words but not a stored word, so `contains("ca")` is `false`: the `end` flag is what separates "is a word" from "is a prefix". One array node is 216 bytes (26 pointers of 8 bytes plus the flag) even if it has a single child; a `HashMap` node is small when sparse but pays hashing and a heap table per node. The map trie handles `naïve` and `naïf` because it keys on `char`, not on a letter number, and `with_prefix` walks down to the prefix and then collects every word below it with a stack. Rule of thumb: **array children for a small fixed alphabet and speed** (LeetCode), **`HashMap` children for Unicode or large alphabets**.

## 8. Deep trees and the stack

```rust
let mut chain = ArenaBst::default();
chain.nodes.push(ANode { val: 0, left: None, right: None, parent: None });
for i in 1..200_000usize {
    chain.nodes.push(ANode { val: i as i32, left: None, right: Some(i), parent: Some(i - 1) });
    chain.nodes[i - 1].right = Some(i);
}
println!("depth of the last = {}", chain.depth(199_999));
```

```text
== 8. a very deep tree without recursion ==
  chain of 200000 nodes, depth of the last = 199999
```

**What just happened:** a chain of 200 000 nodes (a worst-case BST) was built and measured with a loop, using almost no stack. A recursive `max_depth` over the same shape would need 200 000 nested calls; depending on the frame size that may or may not fit in the main-thread stack (usually 8 MiB on Linux, set by `ulimit -s`, not by Rust), and if it does not, the program **aborts** with a stack overflow (no `Result` to catch). LeetCode's trees have at most about 10⁴ nodes, so recursion is fine there; production code and your own libraries should use explicit stacks or arenas. Dropping a deep `Rc` or `Box` tree is recursive too (the hidden recursion of [lesson 09](09_linked_lists_in_rust.md) §6).

## Visualize it

```mermaid
flowchart TD
    A["Which tree do you need?"] --> B{"Is the tree given to you<br/>as Option of Rc RefCell?"}
    B -- "yes (LeetCode signature)" --> C["Rc RefCell TreeNode:<br/>borrow, clone the Rc, keep borrows short"]
    B -- "no, you define it" --> D{"Do you need parent<br/>links or many cross links?"}
    D -- "yes" --> E["Arena: Vec of nodes<br/>plus usize indices"]
    D -- "no" --> F{"Is it a prefix tree<br/>over words?"}
    F -- "yes" --> G["Trie: array children (a to z)<br/>or HashMap children"]
    F -- "no" --> H["Box children:<br/>Option of Box Node"]
```

```text
Inorder walk with an explicit stack on the BST   4
                                               /   \
                                              2     6
                                             / \   / \
                                            1   3 5   7

step   cur   stack (bottom -> top)   action
 1     4     []                      push 4, go left
 2     2     [4]                     push 2, go left
 3     1     [4, 2]                  push 1, go left (None)
 4     -     [4, 2, 1]               pop 1: VISIT 1, go right (None)
 5     -     [4, 2]                  pop 2: VISIT 2, go right -> 3
 6     3     [4]                     push 3, go left (None)
 7     -     [4, 3]                  pop 3: VISIT 3, go right (None)
 8     -     [4]                     pop 4: VISIT 4, go right -> 6   ... and so on: 5, 6, 7
visited: 1 2 3 4 5 6 7
```

**Reading the plot:** the flowchart is the decision of this lesson: you do not choose `Rc<RefCell<…>>`, the judge does, and everywhere else the simpler representation wins. The table traces the iterative inorder walk: the stack holds exactly the ancestors whose left subtree is still being explored. A node is **visited when it is popped**, which is after its whole left subtree and before its right one. The same loop, with one more line in step 8, finishes the tree.

## Common mistakes

- **Taking the compiler's hint to `&root.borrow().left`.** The temporary `Ref` dies at the end of the statement. Use `.clone()` on the `Option<Rc<…>>`: it copies a pointer and bumps a counter.
- **Holding a `borrow()` across a `borrow_mut()` of the same node.** `RefCell already borrowed` panic at run time. Close the first borrow (a block, or `let v = node.borrow().val;`) before the second.
- **Cloning a whole `Box` tree to dodge the borrow checker.** It copies every node and changes the algorithm's cost. Use `&`/`&mut` cursors, or `as_deref()`.
- **Validating a BST by comparing with the parent only.** Pass `(low, high)` bounds down. Use `Option<i32>` bounds, not `i32::MIN`/`MAX` sentinels.
- **Reading `queue.len()` inside the level loop.** It changes as you push. Take the width once at the start of the round (`for _ in 0..queue.len()` does that).
- **Recursing on a chain-shaped tree.** Deep trees overflow the stack and abort. Iterate with a stack, or use an arena.
- **Indexing a trie with a `u8` or `char`.** E0277: `usize` only. Write `(b - b'a') as usize`, and make sure the input really is lowercase before subtracting.
- **Forgetting the `end` flag.** Then `search("app")` answers `true` for any prefix of a stored word. Keep "is a prefix" (`starts_with`) and "is a word" (`search`) separate.
- **Two live `&mut` into one arena `Vec`.** E0499. Copy the value out, keep indices, or `split_at_mut`.
- **Using `Rc<RefCell<…>>` in your own tree because the judge does.** It adds counters, a borrow flag and panics for no benefit. Use `Box` (single owner) or an arena.

## Interview corner

**Q1. Why does LeetCode's Rust `TreeNode` use `Option<Rc<RefCell<TreeNode>>>`?**

<details><summary>Answer</summary>

`Option` is "child or none". `Rc` allows several owners of one node, which the judge's test harness and some problems need. `RefCell` allows mutation through a shared `Rc`, with the borrowing rules checked at run time (a violation panics). The price is run-time overhead and `borrow()`/`clone()` noise in every solution. In your own code a tree has a single owner per node, so `Option<Box<Node>>` is simpler and faster.
</details>

**Q2. Name the four traversal orders and what each is good for.**

<details><summary>Answer</summary>

Preorder (root, left, right): copying or serialising a tree. Inorder (left, root, right): reading a BST in sorted order. Postorder (left, right, root): anything that needs the children's results first, such as heights or deleting a tree. Level order: BFS with a queue, for "by depth" questions. The first three are depth-first (stack or recursion), the last is breadth-first (queue). All are O(n) time.
</details>

**Q3. Implement inorder traversal without recursion.**

<details><summary>Answer</summary>

Keep a stack and a cursor. While the cursor is a node, push it and move left. When it is empty, pop a node, visit it, and set the cursor to its right child. Stop when the cursor is empty and the stack is empty. O(n) time, O(h) space for a tree of height h. In Rust the stack holds `Rc<RefCell<TreeNode>>` handles cloned from the children (a counter bump, not a copy).
</details>

**Q4. How do you validate a binary search tree, and what is the common wrong answer?**

<details><summary>Answer</summary>

Recurse with an allowed interval `(low, high)`: a node must lie strictly inside it; the left child gets `(low, node.val)` and the right child `(node.val, high)`. The wrong answer compares each node only with its parent, which accepts a tree where a node in the right subtree is smaller than the root. Equivalent alternative: an inorder walk must produce a strictly increasing sequence. Use `Option` bounds (or `i64`) so that `i32::MIN` and `i32::MAX` values are handled.
</details>

**Q5. What is the complexity of BST operations, and when does it degrade?**

<details><summary>Answer</summary>

Search, insert and delete are O(h) where h is the height: O(log n) when the tree is balanced, O(n) when it is a chain, which is what sorted-order insertion produces. Self-balancing trees (AVL, red-black, the B-tree behind `BTreeMap`) keep h at O(log n). In Rust, use `BTreeMap`/`BTreeSet` ([lesson 06](06_btreemap_and_btreeset_sorted_containers.md)) instead of writing a balanced tree.
</details>

**Q6. Why can a tree-heavy Rust program prefer an arena (`Vec<Node>` plus indices)?**

<details><summary>Answer</summary>

No allocation per node (one `Vec`), good cache locality, no ownership or lifetime puzzles (a node refers to another by `usize`), parent and cross links need no `Weak`, and dropping is one deallocation with no recursion. The costs: indices are unchecked by the type system and can go stale after removals, and you cannot hold two `&mut` into the `Vec` at once (copy values out, keep indices, or `split_at_mut`).
</details>

**Q7. Trie versus `HashSet<String>`: when do you use a trie, and how do you lay it out in Rust?**

<details><summary>Answer</summary>

A trie answers prefix questions (autocomplete, "starts with", longest common prefix, word search on a grid) in O(L) and shares storage between words with a common prefix. A `HashSet` answers exact membership in O(L) hashing but cannot answer prefix queries without scanning. Layout: `[Option<Box<Node>>; 26]` for lowercase letters (fast, 216 bytes per node), `HashMap<char, Node>` for large alphabets, with an `end: bool` flag marking complete words.
</details>

## Exercises

Open `09-rust/code/exercises/src/ds_trees.rs`, replace each `todo!()`, then run `cargo test -p exercises ds_trees` (from `09-rust/code`) until all seven tests pass. Reference solutions: `09-rust/code/solutions/src/ds_trees.rs`. The module defines LeetCode's `TreeNode`, and ready-made `from_level_order` and `to_level_order` helpers for your own tests. The judge's signatures take the root by value; the solutions keep that and clone `Rc` handles where needed.

### Exercise 1 — Binary Tree Inorder Traversal (easy)

`Solution::inorder_traversal(root) -> Vec<i32>` ([LeetCode 94](https://leetcode.com/problems/binary-tree-inorder-traversal/), Easy): return the inorder values, **iteratively** with an explicit stack.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn inorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut out = Vec::new();
        let mut stack: Vec<Rc<RefCell<TreeNode>>> = Vec::new();
        let mut cur = root;
        while cur.is_some() || !stack.is_empty() {
            while let Some(node) = cur {
                cur = node.borrow().left.clone(); // walk left as far as possible ...
                stack.push(node); // ... remembering the way back
            }
            let node = stack.pop().unwrap();
            out.push(node.borrow().val); // visit
            cur = node.borrow().right.clone(); // then the right subtree
        }
        out
    }
}
```
Walk left pushing every node, pop and visit, then continue in the right child. The `borrow()` temporaries last one statement each, so no `RefCell` guard is alive when the next one is taken.
</details>

### Exercise 2 — Binary Tree Level Order Traversal (medium)

`Solution::level_order(root) -> Vec<Vec<i32>>` ([LeetCode 102](https://leetcode.com/problems/binary-tree-level-order-traversal/), Medium): the values level by level, left to right.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut levels = Vec::new();
        let mut queue = VecDeque::new();
        if let Some(node) = root {
            queue.push_back(node);
        }
        while !queue.is_empty() {
            let mut level = Vec::new();
            for _ in 0..queue.len() {
                // `len()` is read once: it is this level's width
                let node = queue.pop_front().unwrap();
                level.push(node.borrow().val);
                if let Some(left) = node.borrow().left.clone() {
                    queue.push_back(left);
                }
                if let Some(right) = node.borrow().right.clone() {
                    queue.push_back(right);
                }
            }
            levels.push(level);
        }
        levels
    }
}
```
A `VecDeque` holds the frontier; each round processes exactly `queue.len()` nodes (the range `0..queue.len()` is evaluated once) and pushes their children for the next round.
</details>

### Exercise 3 — Maximum Depth of Binary Tree (easy)

`Solution::max_depth(root) -> i32` ([LeetCode 104](https://leetcode.com/problems/maximum-depth-of-binary-tree/), Easy): the number of nodes on the longest root-to-leaf path (0 for an empty tree).

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        match root {
            None => 0,
            Some(node) => {
                let node = node.borrow();
                1 + Self::max_depth(node.left.clone()).max(Self::max_depth(node.right.clone()))
            }
        }
    }
}
```
Postorder thinking: a tree is one node plus its deeper subtree. Cloning `node.left` clones the `Option<Rc<…>>` only.
</details>

### Exercise 4 — Validate Binary Search Tree (medium)

`Solution::is_valid_bst(root) -> bool` ([LeetCode 98](https://leetcode.com/problems/validate-binary-search-tree/), Medium): strictly smaller values to the left, strictly larger to the right, at **every** level. Duplicates make a tree invalid, and `i32::MIN` / `i32::MAX` are legal values.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        Self::within(&root, None, None)
    }

    fn within(node: &Option<Rc<RefCell<TreeNode>>>, low: Option<i32>, high: Option<i32>) -> bool {
        match node {
            None => true,
            Some(rc) => {
                let n = rc.borrow();
                low.is_none_or(|lo| n.val > lo)
                    && high.is_none_or(|hi| n.val < hi)
                    && Self::within(&n.left, low, Some(n.val))
                    && Self::within(&n.right, Some(n.val), high)
            }
        }
    }
}
```
The helper `within` carries `Option<i32>` bounds, tightened on the way down, so a node deep in the right subtree is still compared with the root. `Option::is_none_or` treats a missing bound as "no limit".
</details>

### Exercise 5 — Kth Smallest Element in a BST (medium)

`Solution::kth_smallest(root, k: i32) -> i32` ([LeetCode 230](https://leetcode.com/problems/kth-smallest-element-in-a-bst/), Medium): the k-th smallest value (1-indexed); `1 <= k <=` the number of nodes.

<details><summary>Solution</summary>

```rust
impl Solution {
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        let mut remaining = k;
        let mut stack: Vec<Rc<RefCell<TreeNode>>> = Vec::new();
        let mut cur = root;
        loop {
            while let Some(node) = cur {
                cur = node.borrow().left.clone();
                stack.push(node);
            }
            let node = stack.pop().expect("k is at most the number of nodes");
            remaining -= 1;
            if remaining == 0 {
                return node.borrow().val;
            }
            cur = node.borrow().right.clone();
        }
    }
}
```
It is exercise 1 with a counter: inorder visits a BST in ascending order, so stop at the k-th visit instead of collecting everything. O(h + k) time.
</details>

### Exercise 6 — Implement Trie (Prefix Tree) (medium)

`Trie` ([LeetCode 208](https://leetcode.com/problems/implement-trie-prefix-tree/), Medium): `new()`, `insert(word)`, `search(word)` (a complete word?) and `starts_with(prefix)`, lowercase letters only. The stub gives you the node type and `new`; the judge calls the methods through `&self`, and we use `&mut self` for `insert`, which LeetCode's Rust editor accepts.

<details><summary>Solution</summary>

```rust
/// One trie node: 26 optional children (one per lowercase letter) and an end-of-word flag.
#[derive(Default)]
struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    end: bool,
}

/// LeetCode 208 — Implement Trie (Prefix Tree), lowercase words only.
#[derive(Default)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Trie::default()
    }

    pub fn insert(&mut self, word: String) {
        let mut node = &mut self.root;
        for b in word.bytes() {
            // `get_or_insert_with` makes the child if it is missing and hands back `&mut Box<TrieNode>`
            node = node.children[(b - b'a') as usize].get_or_insert_with(Default::default);
        }
        node.end = true;
    }

    pub fn search(&self, word: String) -> bool {
        self.walk(&word).is_some_and(|node| node.end)
    }

    pub fn starts_with(&self, prefix: String) -> bool {
        self.walk(&prefix).is_some()
    }

    /// Follow `s` from the root; `None` when some letter has no child.
    fn walk(&self, s: &str) -> Option<&TrieNode> {
        let mut node = &self.root;
        for b in s.bytes() {
            node = node.children[(b - b'a') as usize].as_deref()?;
        }
        Some(node)
    }
}
```
`insert` descends with `get_or_insert_with(Default::default)`, creating missing children, and marks the last node. `search` and `starts_with` share one helper, `walk`, which follows the letters with `as_deref()?` and returns the node reached; they differ only in whether they require the `end` flag.
</details>

## Recap

- LeetCode's tree is `Option<Rc<RefCell<TreeNode>>>`: `Rc` shares, `RefCell` mutates with run-time checks, `Option` is "no child". Read with `borrow()`, descend with `.clone()` (a pointer copy), keep every borrow short.
- Preorder, inorder and postorder differ only in when the root is visited; inorder on a BST is sorted. Level order uses a `VecDeque` and reads `len()` once per level.
- A recursive traversal can be rewritten with an explicit `Vec` stack; do that when depth is unbounded, because a stack overflow aborts the process.
- Validate a BST with bounds passed down, never with the parent alone.
- In your own code, prefer `Option<Box<Node>>` with a `&mut Option<Box<Node>>` slot cursor, or an arena (`Vec<Node>` plus `usize`), which also gives parent links for free.
- Two `&mut` into one `Vec` is E0499: copy values out, keep indices, or `split_at_mut`.
- A trie stores a word per path with an `end` flag: array children for lowercase letters, `HashMap` children for large alphabets.
- Balanced search trees are provided: reach for `BTreeMap` before writing your own.

## Go deeper

- [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — the same ownership puzzles, taken further than lists; read it after this lesson.
- [The Rust Programming Language — `Rc<T>`, the reference counted smart pointer](https://doc.rust-lang.org/book/ch15-04-rc.html) — what `Rc` does and why it gives only shared access.
- [The Rust Programming Language — `RefCell<T>` and the interior mutability pattern](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html) — run-time borrow checking and the panic you saw in section 2.
- [std docs — `Option::is_none_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_none_or) and [`get_or_insert_with`](https://doc.rust-lang.org/std/option/enum.Option.html#method.get_or_insert_with) — the two `Option` helpers used for bounds and tries.
- [std docs — `std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) — the standard balanced search tree: its notes on B-trees explain why it is not a binary tree.
- [Rust compiler error index — E0507](https://doc.rust-lang.org/error_codes/E0507.html) — moving out of a borrow, the error behind most `borrow()` mistakes.
- LeetCode, practise in this order: [Maximum Depth of Binary Tree](https://leetcode.com/problems/maximum-depth-of-binary-tree/) (Easy) · [Binary Tree Inorder Traversal](https://leetcode.com/problems/binary-tree-inorder-traversal/) (Easy) · [Search in a Binary Search Tree](https://leetcode.com/problems/search-in-a-binary-search-tree/) (Easy) · [Binary Tree Level Order Traversal](https://leetcode.com/problems/binary-tree-level-order-traversal/) (Medium) · [Validate Binary Search Tree](https://leetcode.com/problems/validate-binary-search-tree/) (Medium) · [Lowest Common Ancestor of a Binary Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/) (Medium) · [Implement Trie (Prefix Tree)](https://leetcode.com/problems/implement-trie-prefix-tree/) (Medium)

**Next:** [lesson 11 — Graphs, union-find and arenas](11_graphs_union_find_and_arenas.md).
