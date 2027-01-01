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
pub mod dsa_01_complexity_analysis;
pub mod dsa_02_arrays_and_prefix_sums;
pub mod dsa_03_hashing;
pub mod dsa_04_two_pointers;
pub mod dsa_05_sliding_window;
pub mod dsa_06_binary_search;
pub mod dsa_07_sorting_algorithms;
pub mod dsa_08_linked_lists;
pub mod dsa_09_stacks_queues_and_monotonic_structures;
pub mod dsa_10_recursion_and_backtracking;
pub mod dsa_11_trees_and_traversals;
pub mod dsa_12_binary_search_trees;
pub mod dsa_13_heaps_and_priority_queues;
pub mod dsa_14_graphs_fundamentals;
pub mod dsa_15_topological_sort_and_union_find;
pub mod dsa_16_shortest_paths_and_mst;
pub mod dsa_17_tries;
pub mod dsa_18_intervals_and_sweep_line;
pub mod dsa_19_greedy_algorithms;
pub mod dsa_20_dynamic_programming_fundamentals;
pub mod dsa_21_dynamic_programming_patterns;
pub mod dsa_22_bit_manipulation_and_math;
pub mod dsa_23_advanced_data_structures;
pub mod dsa_24_string_algorithms;
pub mod dsa_25_design_a_data_structure;
pub mod dsa_26_avl_trees;
pub mod dsa_27_red_black_trees_and_treaps;
pub mod dsa_28_b_trees_and_skip_lists;
pub mod dsa_29_segment_tree_variants;
pub mod dsa_30_sqrt_decomposition_and_mos_algorithm;
pub mod dsa_31_advanced_tries;
pub mod dsa_32_suffix_arrays_and_palindromes;
pub mod dsa_33_graph_connectivity;
pub mod dsa_34_queries_on_trees;
pub mod dsa_35_max_flow_and_matching;
pub mod dsa_36_digit_and_bitmask_dp;
pub mod dsa_37_dp_optimisations;
pub mod dsa_38_number_theory_and_counting;
pub mod dsa_39_game_theory;
pub mod dsa_40_geometry_and_spatial_structures;
pub mod dsa_41_probabilistic_data_structures;
pub mod enums_and_pattern_matching;
pub mod error_handling;
pub mod functions_and_expressions;
pub mod generics;
pub mod idiomatic_rust_and_patterns;
pub mod iterators;
pub mod lifetimes;
pub mod lld_03_parking_lot;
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
