//! Lesson i05 — Iterators (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises iterators`.

/// Exercise 1: filter, map, sum — no loop, no mutable variable.
pub fn sum_of_squares_of_evens(nums: &[i32]) -> i32 {
    todo!("filter the even numbers, square them, sum — as one iterator chain")
}

/// Exercise 2: the upper-case first letter of every name, as one `String`.
/// Empty names contribute nothing.
pub fn initials(names: &[&str]) -> String {
    todo!(
        "take the first char of each name (skip empty names), upper-case it, collect into a String"
    )
}

/// Exercise 3: how many neighbouring pairs are strictly increasing? (`windows`)
pub fn increasing_pairs(nums: &[i32]) -> usize {
    todo!("look at every neighbouring pair with windows(2) and count the rising ones")
}

/// Exercise 4: your own iterator — the Fibonacci numbers 0, 1, 1, 2, 3, 5, ...
pub struct Fib {
    a: u64,
    b: u64,
}

impl Fib {
    pub fn new() -> Fib {
        todo!("start with a = 0 and b = 1")
    }
}

impl Default for Fib {
    fn default() -> Self {
        Fib::new()
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!("return the current number and advance the pair (a, b) to (b, a + b)")
    }
}

/// Exercise 5: count words (lower-cased, punctuation trimmed from both ends) and return
/// `(word, count)` pairs sorted by count descending, then word ascending.
pub fn word_frequencies(text: &str) -> Vec<(String, usize)> {
    todo!(
        "count lower-cased words with a HashMap, collect the pairs into a Vec, sort by count desc then word asc"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_sum_of_squares_of_evens() {
        assert_eq!(sum_of_squares_of_evens(&[1, 2, 3, 4]), 20);
        assert_eq!(sum_of_squares_of_evens(&[1, 3, 5]), 0);
        assert_eq!(sum_of_squares_of_evens(&[]), 0);
        assert_eq!(sum_of_squares_of_evens(&[-2, 2]), 8);
    }

    #[test]
    fn ex2_initials() {
        assert_eq!(initials(&["ada", "grace", "linus"]), "AGL");
        assert_eq!(initials(&["Alan", "", "turing"]), "AT");
        assert_eq!(initials(&[]), "");
    }

    #[test]
    fn ex3_increasing_pairs() {
        assert_eq!(increasing_pairs(&[1, 2, 3]), 2);
        assert_eq!(increasing_pairs(&[3, 2, 1]), 0);
        assert_eq!(increasing_pairs(&[1, 1, 2, 1, 5]), 2);
        assert_eq!(increasing_pairs(&[7]), 0);
        assert_eq!(increasing_pairs(&[]), 0);
    }

    #[test]
    fn ex4_fib() {
        let first: Vec<u64> = Fib::new().take(10).collect();
        assert_eq!(first, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
        // The adapters work on your iterator for free.
        let even_sum: u64 = Fib::new().take(20).filter(|n| n % 2 == 0).sum();
        assert_eq!(even_sum, 3382);
        let mut f = Fib::new();
        assert_eq!(f.nth(30), Some(832040));
    }

    #[test]
    fn ex5_word_frequencies() {
        let got = word_frequencies("The cat and the hat. The end, and: CAT!");
        let want: Vec<(String, usize)> = vec![
            ("the".to_string(), 3),
            ("and".to_string(), 2),
            ("cat".to_string(), 2),
            ("end".to_string(), 1),
            ("hat".to_string(), 1),
        ];
        assert_eq!(got, want);
        assert!(word_frequencies("  ...  ").is_empty());
    }
}
