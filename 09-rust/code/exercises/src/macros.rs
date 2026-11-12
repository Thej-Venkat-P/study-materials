//! Advanced lesson 05 — Macros (exercises): `macro_rules!` with repetition, recursion
//! and item generation. Each macro is used by an ordinary function, so the tests exercise it.

use std::collections::BTreeMap;

/// Exercise 1: `btree!("a" => 1, "b" => 2)` builds a `BTreeMap`. A trailing comma must be
/// accepted, and `btree!()` with no entries must give an empty map.
macro_rules! btree {
    ($($key:expr => $value:expr),* $(,)?) => {{ todo!("create a mutable BTreeMap, insert every pair with a repetition, return the map") }};
}

pub fn small_table() -> BTreeMap<&'static str, i32> {
    btree! {
        "one" => 1,
        "two" => 2,
        "three" => 3,
    }
}

pub fn empty_table() -> BTreeMap<&'static str, i32> {
    btree!()
}

/// Exercise 2: `max_of!(a, b, c, ...)` returns the largest argument (at least one).
/// Write it recursively: one argument is itself; otherwise compare the first with the
/// maximum of the rest.
macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        todo!("bind the first value and the max of the rest (recursive call) to variables, return the larger")
    }};
}

pub fn biggest(a: i32, b: i32, c: i32) -> i32 {
    max_of!(a, b, c)
}

pub fn biggest_float() -> f64 {
    max_of!(1.5, 9.25, 3.0, 2.0)
}

/// Exercise 3: a macro that generates one `impl` per type listed.
pub trait Describe {
    fn describe(&self) -> String;
}

macro_rules! impl_describe {
    ($($t:ty),* $(,)?) => {
        $(
            impl Describe for $t {
                fn describe(&self) -> String {
                    todo!("format the type name with stringify!($t) and the value with Debug, like: i32 = 5")
                }
            }
        )*
    };
}

impl_describe!(i32, bool, String);

/// Exercise 4: `strings!["a", "b"]` makes a `Vec<String>` from string literals.
macro_rules! strings {
    ($($s:expr),* $(,)?) => {
        todo!("build a Vec of String with vec! and a repetition that calls to_string")
    };
}

pub fn names() -> Vec<String> {
    strings!["ada", "grace", "linus"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn btree_macro_builds_a_sorted_map() {
        let t = small_table();
        assert_eq!(t.len(), 3);
        assert_eq!(t["two"], 2);
        let keys: Vec<_> = t.keys().copied().collect();
        assert_eq!(keys, vec!["one", "three", "two"]);
        assert!(empty_table().is_empty());
    }

    #[test]
    fn max_of_finds_the_largest() {
        assert_eq!(biggest(3, 9, 4), 9);
        assert_eq!(biggest(7, 1, 2), 7);
        assert_eq!(biggest(-5, -9, -1), -1);
        assert_eq!(biggest_float(), 9.25);
        assert_eq!(max_of!(42), 42);
    }

    #[test]
    fn impl_describe_generates_impls() {
        assert_eq!(5.describe(), "i32 = 5");
        assert_eq!(true.describe(), "bool = true");
        assert_eq!(String::from("hi").describe(), "String = \"hi\"");
    }

    #[test]
    fn strings_macro_makes_owned_strings() {
        assert_eq!(
            names(),
            vec!["ada".to_string(), "grace".into(), "linus".into()]
        );
    }
}
