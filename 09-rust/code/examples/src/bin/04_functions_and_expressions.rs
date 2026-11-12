//! Lesson 04 example — functions, statements vs expressions, return values, blocks, early return.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 04_functions_and_expressions

/// A function with two parameters and a return type. The last line has no `;`, so it is the result.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Parameters must have types, and the return type follows `->`.
fn area(width: f64, height: f64) -> f64 {
    width * height
}

/// Returns two values at once, as a tuple.
fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}

/// `return` leaves the function early; the last expression covers the normal case.
fn safe_divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0; // early exit
    }
    a / b
}

/// No `->` means the function returns `()`, the unit value.
fn log(message: &str) {
    println!("    [log] {message}");
}

/// A parameter is immutable like any `let`; `mut` makes the local copy changeable.
fn count_down(mut n: u32) -> u32 {
    while n > 3 {
        n -= 1;
    }
    n
}

/// A function that never returns has the special type `!`.
fn give_up(reason: &str) -> ! {
    panic!("giving up: {reason}")
}

/// The `if` below is an expression whose branches are `i32` and `!` (which fits anywhere).
fn checked(value: i32, allowed: bool) -> i32 {
    if allowed {
        value
    } else {
        give_up("not allowed")
    }
}

fn main() {
    println!("1. Calling functions");
    println!("  add(2, 3) = {}", add(2, 3));
    println!("  area(3.0, 4.5) = {}", area(3.0, 4.5));
    println!("  min_max(9, 4) = {:?}", min_max(9, 4));
    println!(
        "  defined AFTER main, called from main: {}",
        defined_later(5)
    );

    println!("\n2. Statements vs expressions");
    let y = {
        let x = 3; // a statement inside the block
        x + 1 // the block's value: no semicolon
    };
    println!("  the block evaluated to {y}");
    #[allow(clippy::let_unit_value)] // the point of the demo: this block's value is ()
    let with_semicolon = {
        let x = 3;
        log(&format!("x is {x}")); // ends with `;`, so the block has no value
    };
    println!("  with a semicolon the block is {with_semicolon:?}");

    println!("\n3. Early return");
    println!("  safe_divide(10, 2) = {}", safe_divide(10, 2));
    println!("  safe_divide(10, 0) = {}", safe_divide(10, 0));

    println!("\n4. Unit: functions that return nothing");
    #[allow(clippy::let_unit_value)]
    let result = log("hello");
    println!("  log returned {result:?}");

    println!("\n5. Mutable parameters and diverging functions");
    println!("  count_down(10) = {}", count_down(10));
    println!("  checked(7, true) = {}", checked(7, true));

    println!("\n6. Functions are values");
    let operation: fn(i32, i32) -> i32 = add;
    println!("  operation(10, 20) = {}", operation(10, 20));
}

fn defined_later(n: i32) -> i32 {
    n * n
}
