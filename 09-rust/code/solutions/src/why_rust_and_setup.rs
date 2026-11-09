//! Lesson 01 — Why Rust and setup (solutions).

/// Exercise 1: build the greeting with `format!`, which returns a new `String`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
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
