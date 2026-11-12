//! Lesson 01 — Why Rust and setup. Replace each `todo!()`, then run:
//!     cargo test -p exercises why_rust_and_setup
//!
//! These exercises are tiny on purpose: the goal is to practise the loop
//! "edit → `cargo test` → read the message → edit again".

/// Exercise 1: return the number `42`.
///
/// Hint: the last line of a function, written *without* a semicolon, is its return value.
pub fn answer() -> i32 {
    todo!("return 42")
}

/// Exercise 2: return the sum of `a` and `b`.
pub fn add(a: i32, b: i32) -> i32 {
    todo!("add the two numbers")
}

/// Exercise 3: return a greeting such as `"Hello, Ferris!"` for `name = "Ferris"`.
///
/// Hint: `format!` works like `println!` but returns a `String` instead of printing.
pub fn greet(name: &str) -> String {
    todo!("build the greeting with format!")
}

/// Exercise 4: return `text` in capital letters, followed by `"!"` — `"hi"` → `"HI!"`.
///
/// Hint: `text.to_uppercase()` gives a new, upper-cased `String`.
pub fn shout(text: &str) -> String {
    todo!("upper-case the text and add an exclamation mark")
}

/// Exercise 5: frame a title with `==` on both sides — `"Rust"` → `"== Rust =="`.
/// An empty title gives `"==  =="` (two spaces between the bars).
pub fn banner(title: &str) -> String {
    todo!("use format! with the title in the middle")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_answer() {
        assert_eq!(answer(), 42);
    }

    #[test]
    fn ex2_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-4, 4), 0);
        assert_eq!(add(-10, -5), -15);
    }

    #[test]
    fn ex3_greet() {
        assert_eq!(greet("Ferris"), "Hello, Ferris!");
        assert_eq!(greet("Python"), "Hello, Python!");
    }

    #[test]
    fn ex4_shout() {
        assert_eq!(shout("hi"), "HI!");
        assert_eq!(shout("Cargo test"), "CARGO TEST!");
        assert_eq!(shout(""), "!");
    }

    #[test]
    fn ex5_banner() {
        assert_eq!(banner("Rust"), "== Rust ==");
        assert_eq!(banner("Lesson 01"), "== Lesson 01 ==");
        assert_eq!(banner(""), "==  ==");
    }
}
