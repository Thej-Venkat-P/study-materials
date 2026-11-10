//! Lesson 06 — Ownership. Replace each `todo!()`, then run:
//!     cargo test -p exercises ownership

/// Exercise 1: you **own** `s`. Append `"!"` to it and give it back.
/// Hint: a parameter you own can be re-bound as mutable: `let mut s = s;`.
pub fn take_and_return(s: String) -> String {
    todo!("make s mutable, push '!', return it")
}

/// Exercise 2: return a vector containing `n` copies of `s`.
/// Clone only `n - 1` times — move the original into the vector last. For `n == 0`, return an
/// empty vector (and `s` is simply dropped).
pub fn make_copies(s: String, n: usize) -> Vec<String> {
    todo!("clone n - 1 times, then move s in")
}

/// Exercise 3: you own both strings. Return the longer one (the first one on a tie);
/// the other one is dropped automatically when the function returns.
pub fn longest_owned(a: String, b: String) -> String {
    todo!("compare lengths and return one of them")
}

/// Exercise 4: take the tuple apart and build a new one in the opposite order.
/// The String moves out of the tuple; the i32 is copied.
pub fn swap_pair(pair: (String, i32)) -> (i32, String) {
    todo!("destructure with let (text, number) = pair;")
}

/// Exercise 5: consume the vector and join its strings with single spaces.
/// Hint: `for part in parts` takes each String by value.
pub fn concat_all(parts: Vec<String>) -> String {
    todo!("loop over parts by value and build one String")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_take_and_return() {
        assert_eq!(take_and_return(String::from("hi")), "hi!");
        assert_eq!(take_and_return(String::new()), "!");
    }

    #[test]
    fn ex2_make_copies() {
        assert_eq!(make_copies(String::from("ab"), 3), vec!["ab", "ab", "ab"]);
        assert_eq!(make_copies(String::from("x"), 1), vec!["x"]);
        assert!(make_copies(String::from("gone"), 0).is_empty());
    }

    #[test]
    fn ex3_longest_owned() {
        assert_eq!(
            longest_owned(String::from("apple"), String::from("fig")),
            "apple"
        );
        assert_eq!(
            longest_owned(String::from("fig"), String::from("banana")),
            "banana"
        );
        assert_eq!(
            longest_owned(String::from("tie"), String::from("two")),
            "tie"
        );
    }

    #[test]
    fn ex4_swap_pair() {
        assert_eq!(
            swap_pair((String::from("age"), 7)),
            (7, String::from("age"))
        );
    }

    #[test]
    fn ex5_concat_all() {
        let parts = vec![
            String::from("own"),
            String::from("move"),
            String::from("drop"),
        ];
        assert_eq!(concat_all(parts), "own move drop");
        assert_eq!(concat_all(Vec::new()), "");
    }
}
