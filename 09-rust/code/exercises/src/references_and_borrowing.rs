//! Lesson 07 — References and borrowing (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises references_and_borrowing`.

/// Exercise 1: borrow a slice of owned strings; the caller keeps ownership.
pub fn total_len(words: &[String]) -> usize {
    todo!("add up the length of every word; borrow, do not consume")
}

/// Exercise 2: a mutable reference lets you change the caller's String in place.
#[allow(clippy::ptr_arg)] // the real solution needs String (push), not str
pub fn shout(s: &mut String) {
    todo!("make the text upper case, then append an exclamation mark")
}

/// Exercise 3: return a slice of the input — a borrowed window, not a new String.
pub fn first_word(s: &str) -> &str {
    todo!("everything before the first space (the whole text if there is no space)")
}

/// Exercise 4: edit every element through a mutable slice.
pub fn double_all(values: &mut [i32]) {
    todo!("multiply each element by two, in place")
}

/// Exercise 5: read first, write after — keep the two borrows apart.
pub fn move_max_to_front(values: &mut [i32]) {
    todo!("find the index of the largest element, then swap it with position 0")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_total_len() {
        let words = vec![String::from("ab"), String::from("cde")];
        assert_eq!(total_len(&words), 5);
        assert_eq!(words.len(), 2); // still ours
        assert_eq!(total_len(&[]), 0);
    }

    #[test]
    fn ex2_shout() {
        let mut s = String::from("hey");
        shout(&mut s);
        assert_eq!(s, "HEY!");
    }

    #[test]
    fn ex3_first_word() {
        assert_eq!(first_word("borrow checker"), "borrow");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn ex4_double_all() {
        let mut v = [1, -2, 3];
        double_all(&mut v);
        assert_eq!(v, [2, -4, 6]);
        let mut w = vec![5, 6, 7, 8];
        double_all(&mut w[1..3]);
        assert_eq!(w, vec![5, 12, 14, 8]);
    }

    #[test]
    fn ex5_move_max_to_front() {
        let mut v = [3, 9, 4];
        move_max_to_front(&mut v);
        assert_eq!(v, [9, 3, 4]);
        let mut empty: [i32; 0] = [];
        move_max_to_front(&mut empty);
        let mut one = [7];
        move_max_to_front(&mut one);
        assert_eq!(one, [7]);
    }
}
