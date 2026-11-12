//! Lesson 07 — References and borrowing (reference solutions).

pub fn total_len(words: &[String]) -> usize {
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    total
}

pub fn shout(s: &mut String) {
    *s = s.to_uppercase();
    s.push('!');
}

pub fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

pub fn double_all(values: &mut [i32]) {
    for v in values {
        *v *= 2;
    }
}

pub fn move_max_to_front(values: &mut [i32]) {
    let mut best = 0;
    for i in 1..values.len() {
        if values[i] > values[best] {
            best = i;
        }
    }
    if !values.is_empty() {
        values.swap(0, best);
    }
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
