# {{TITLE}}

**09 · Rust › {{SECTION}}** · ~{{MINUTES}} min · Level: {{LEVEL}} · Prerequisites: {{PREREQ}} · updated: {{DATE}}

> **Run the example:** `cargo run -p examples --bin {{SLUG}}` (from `09-rust/code`)
> **Check your exercises:** `cargo test -p exercises {{MODULE}}` · solutions in `code/solutions/src/{{MODULE}}.rs`

## What you'll learn

- outcome 1
- outcome 2
- outcome 3

## Big picture

Plain-English intuition, an analogy, and why Rust does it this way.

## 1. First concept

Explanation, then a small example:

```rust
fn main() {
    let s = String::from("hello");
    println!("{s}");
}
```

**What just happened:** …

## From Python

| Python | Rust | Why it differs |
|---|---|---|
| `b = a` (both names share one object) | `let b = a;` (ownership moves) | … |

```python
# Python version
```

```rust
// Rust version
```

## Visualize it

```mermaid
flowchart LR
    subgraph Stack
        s1["s1: ptr | len | cap"]
    end
    subgraph Heap
        h["h e l l o"]
    end
    s1 --> h
```

## Common mistakes

Compiler errors you'll meet, in plain words:

- **E0382 — use of moved value**: … → fix: …

## Interview corner

**Q: …?**

<details><summary>Answer</summary>

…
</details>

## Exercises

Open `09-rust/code/exercises/src/{{MODULE}}.rs`, replace each `todo!()`, then run `cargo test -p exercises {{MODULE}}` until everything passes. Reference solutions: `09-rust/code/solutions/src/{{MODULE}}.rs` (`cargo test -p solutions`).

### Exercise 1 — … (easy)

### Exercise 2 — … (medium)

### Exercise 3 — … (hard)

## Recap

- key point 1
- key point 2

## Go deeper

- [The Rust Book — chapter](https://doc.rust-lang.org/book/) — …
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — …
- [Rust for Python Programmers](https://microsoft.github.io/RustTraining/python-book/) — …
