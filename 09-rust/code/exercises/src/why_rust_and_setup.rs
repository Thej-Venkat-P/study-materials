//! Lesson 01 — Why Rust and setup.

/// Exercise 1: return a greeting such as `"Hello, Ferris!"` for `name = "Ferris"`.
///
/// Hint: `format!` works like `println!` but returns a `String` instead of printing.
pub fn greet(name: &str) -> String {
    todo!("build the greeting with format!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greet("Ferris"), "Hello, Ferris!");
        assert_eq!(greet("Python"), "Hello, Python!");
    }
}
