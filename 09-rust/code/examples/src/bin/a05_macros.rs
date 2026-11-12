//! Advanced lesson 05 example — `macro_rules!`: matchers, repetition, recursion,
//! hygiene, and macros that generate items.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a05_macros

use std::collections::BTreeMap;

/// The smallest macro: one rule, one `expr` fragment.
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

/// Repetition: any number of comma-separated expressions, an optional trailing comma.
macro_rules! my_vec {
    ($($item:expr),* $(,)?) => {{
        #[allow(unused_mut)] // my_vec![] never pushes
        let mut v = Vec::new();
        $( v.push($item); )*
        v
    }};
}

/// Several rules, tried in order; the second one is recursive.
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

/// Key => value pairs.
macro_rules! btree {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

/// Hygiene: `tmp` inside the macro is a different variable from the caller's `tmp`.
macro_rules! swap_via_tmp {
    ($a:expr, $b:expr) => {{
        let tmp = $a;
        $a = $b;
        $b = tmp;
    }};
}

/// A macro that writes items: one function per name.
macro_rules! make_getters {
    ($($name:ident => $value:expr),* $(,)?) => {
        $( fn $name() -> i32 { $value } )*
    };
}

make_getters!(ten => 10, answer => 42);

macro_rules! show {
    ($e:expr) => {
        println!("  {} = {:?}", stringify!($e), $e)
    };
}

fn main() {
    println!("== 1. a first macro ==");
    println!("  square!(7) = {}", square!(7));
    println!(
        "  square!(1 + 2) = {}  (an expr fragment keeps its grouping)",
        square!(1 + 2)
    );

    println!("== 2. repetition ==");
    let v = my_vec![1, 2, 3,];
    let empty: Vec<i32> = my_vec![];
    println!("  my_vec![1, 2, 3,] = {v:?}, my_vec![] = {empty:?}");
    println!("  count!(a b c d) = {}", count!(a b c d));
    let table = btree! { "x" => 1, "y" => 2 };
    println!("  btree! = {table:?}");

    println!("== 3. hygiene ==");
    let mut tmp = 1;
    let mut other = 2;
    swap_via_tmp!(tmp, other);
    println!("  after swap: tmp = {tmp}, other = {other}");

    println!("== 4. generating items ==");
    println!("  ten() = {}, answer() = {}", ten(), answer());

    println!("== 5. stringify! shows the code ==");
    show!(1 + 2 * 3);
    show!(vec![10, 20].len());
    show!("macro".to_uppercase());
}
