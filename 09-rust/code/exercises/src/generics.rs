//! Lesson i01 — Generics (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises generics`.

/// Exercise 1: the largest item of a slice, or `None` when it is empty.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!("walk the slice keeping the biggest item seen so far; None for an empty slice")
}

/// Exercise 2: a generic pair.
#[derive(Debug, PartialEq)]
pub struct Pair<T> {
    pub first: T,
    pub second: T,
}

impl<T> Pair<T> {
    pub fn new(first: T, second: T) -> Self {
        todo!("build a Pair from the two values")
    }

    /// Consume the pair and return it with the two values exchanged.
    pub fn swapped(self) -> Pair<T> {
        todo!("return a Pair whose first is our second and vice versa")
    }
}

impl<T: PartialOrd> Pair<T> {
    /// A reference to the larger of the two (the first one on a tie).
    pub fn larger(&self) -> &T {
        todo!("compare second > first and return a reference to the winner")
    }
}

/// Exercise 3: how many items equal `target`?
pub fn count_equal<T: PartialEq>(items: &[T], target: &T) -> usize {
    todo!("count the items that are equal to target")
}

/// Exercise 4: a generic stack backed by a `Vec<T>`.
#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        todo!("an empty stack")
    }

    pub fn push(&mut self, item: T) {
        todo!("add to the top")
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!("remove and return the top item, or None")
    }

    pub fn peek(&self) -> Option<&T> {
        todo!("look at the top item without removing it")
    }

    pub fn len(&self) -> usize {
        todo!("number of items")
    }

    pub fn is_empty(&self) -> bool {
        todo!("true when there are no items")
    }
}

/// Exercise 5: const generics — works for arrays of any length `N`.
pub fn reversed<T: Copy, const N: usize>(array: [T; N]) -> [T; N] {
    todo!("return a copy of the array with the elements in reverse order")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_largest() {
        assert_eq!(largest(&[3, 9, 4]), Some(9));
        assert_eq!(largest(&[1.5, -2.0]), Some(1.5));
        assert_eq!(largest(&['x', 'b', 'z']), Some('z'));
        let empty: [i32; 0] = [];
        assert_eq!(largest(&empty), None);
    }

    #[test]
    fn ex2_pair() {
        let p = Pair::new(1, 2);
        assert_eq!(p.larger(), &2);
        assert_eq!(p.swapped(), Pair::new(2, 1));
        let words = Pair::new(String::from("pear"), String::from("apple"));
        assert_eq!(words.larger(), "pear");
        let tie = Pair::new(5, 5);
        assert!(std::ptr::eq(tie.larger(), &tie.first));
    }

    #[test]
    fn ex3_count_equal() {
        assert_eq!(count_equal(&[1, 2, 1, 3, 1], &1), 3);
        let words = [String::from("a"), String::from("b"), String::from("a")];
        assert_eq!(count_equal(&words, &String::from("a")), 2);
        assert_eq!(count_equal(&[1.5, 2.5], &9.0), 0);
    }

    #[test]
    fn ex4_stack() {
        let mut s: Stack<&str> = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.pop(), None);
        assert_eq!(s.peek(), None);
        s.push("a");
        s.push("b");
        assert_eq!(s.len(), 2);
        assert_eq!(s.peek(), Some(&"b"));
        assert_eq!(s.pop(), Some("b"));
        assert_eq!(s.pop(), Some("a"));
        assert!(s.is_empty());
        let mut n = Stack::new();
        n.push(10);
        assert_eq!(n.pop(), Some(10));
    }

    #[test]
    fn ex5_reversed() {
        assert_eq!(reversed([1, 2, 3]), [3, 2, 1]);
        assert_eq!(reversed(['a', 'b']), ['b', 'a']);
        let empty: [u8; 0] = [];
        assert_eq!(reversed(empty), []);
        assert_eq!(reversed([1.5; 4]), [1.5; 4]);
    }
}
