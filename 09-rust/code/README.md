# Rust track code

A Cargo workspace with three crates. Run every command from this folder (`09-rust/code`).

| Crate | What's in it | Command |
|---|---|---|
| `examples` | one runnable program per lesson (`src/bin/NN_lesson.rs`) | `cargo run -p examples --bin 06_ownership` |
| `exercises` | your exercises: replace each `todo!()` | `cargo test -p exercises ownership` (fails until solved) |
| `solutions` | reference solutions with the same tests | `cargo test -p solutions` |

Other useful commands:

```bash
cargo check            # fast type-check without building binaries
cargo clippy           # lints: idiomatic-Rust suggestions
cargo fmt              # format the code
```

The lessons themselves are the markdown files in [`../`](../README.md).
