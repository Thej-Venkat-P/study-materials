//! Exercises for the Rust track — one module per lesson.
//!
//! Replace every `todo!()` with your own code, then run (from `09-rust/code`):
//!
//! ```text
//! cargo test -p exercises <module>      # e.g. cargo test -p exercises ownership
//! ```
//!
//! Tests fail until you solve them; that's expected. Reference solutions live in the
//! `solutions` crate (`cargo test -p solutions`).

// Unsolved exercises have unused parameters; don't drown the compiler output in warnings.
#![allow(unused_variables, dead_code)]

pub mod advanced_traits;
pub mod async_rust_and_tokio;
pub mod closures;
pub mod collections;
pub mod compound_types_and_strings_intro;
pub mod concurrency_threads_and_channels;
pub mod control_flow;
pub mod dispatch_and_memory_layout;
pub mod ds_advanced;
pub mod ds_binary_search;
pub mod ds_btree;
pub mod ds_choosing;
pub mod ds_complexity;
pub mod ds_graphs;
pub mod ds_hashmap_and_hashset;
pub mod ds_heaps;
pub mod ds_linked_lists;
pub mod ds_stacks_queues;
pub mod ds_strings_and_bytes;
pub mod ds_trees;
pub mod ds_vec_and_slices;
pub mod enums_and_pattern_matching;
pub mod error_handling;
pub mod functions_and_expressions;
pub mod generics;
pub mod idiomatic_rust_and_patterns;
pub mod iterators;
pub mod lifetimes;
pub mod macros;
pub mod modules_crates_and_cargo;
pub mod ownership;
pub mod performance_and_profiling;
pub mod references_and_borrowing;
pub mod rust_and_python_interop;
pub mod rust_for_data_and_ml;
pub mod smart_pointers_and_interior_mutability;
pub mod strings_text_and_formatting;
pub mod structs_and_methods;
pub mod testing_docs_and_tooling;
pub mod traits;
pub mod unsafe_rust_and_ffi;
pub mod variables_types_and_mutability;
pub mod why_rust_and_setup;
