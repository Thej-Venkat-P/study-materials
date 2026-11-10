//! Lesson 06 — Ownership (solutions).

/// Exercise 1: owning `s` means we may mutate it (after re-binding as `mut`) and hand it back.
pub fn take_and_return(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

/// Exercise 2: `clone` makes new heap copies; the original is moved in last, so no clone is wasted.
pub fn make_copies(s: String, n: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(n);
    if n == 0 {
        return out; // `s` is dropped here
    }
    for _ in 1..n {
        out.push(s.clone());
    }
    out.push(s); // the original moves into the vector
    out
}

/// Exercise 3: return one owned String by moving it out; the other is dropped at the end.
pub fn longest_owned(a: String, b: String) -> String {
    if b.len() > a.len() { b } else { a }
}

/// Exercise 4: destructuring moves the String out of the tuple; the i32 is Copy.
pub fn swap_pair(pair: (String, i32)) -> (i32, String) {
    let (text, number) = pair;
    (number, text)
}

/// Exercise 5: iterating by value consumes the vector, moving each String out.
pub fn concat_all(parts: Vec<String>) -> String {
    let mut out = String::new();
    for part in parts {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&part); // borrowing `part` to copy its text (borrowing is lesson 07)
    }
    out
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
