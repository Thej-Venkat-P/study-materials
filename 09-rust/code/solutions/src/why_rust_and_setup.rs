//! Lesson 01 — Why Rust and setup (solutions).

/// Exercise 1: a bare expression on the last line is the function's return value.
pub fn answer() -> i32 {
    42
}

/// Exercise 2: `a + b` is an expression of type `i32`, matching the return type.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Exercise 3: `format!` fills the `{name}` placeholder and returns a new `String`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// Exercise 4: `to_uppercase` returns a new `String`; `format!` appends the `!`.
pub fn shout(text: &str) -> String {
    format!("{}!", text.to_uppercase())
}

/// Exercise 5: the spaces around `{title}` are literal text in the format string.
pub fn banner(title: &str) -> String {
    format!("== {title} ==")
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
