//! Lesson i03 — Lifetimes (solutions).

/// Exercise 1: the longer of two strings (the first one on a tie). Both inputs and the
/// output share the lifetime `'a`.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

/// Exercise 2: one input reference, so elision ties the output to it.
pub fn longest_word(text: &str) -> &str {
    let mut best = "";
    for word in text.split_whitespace() {
        if word.len() > best.len() {
            best = word;
        }
    }
    best
}

/// Exercise 3: a struct that borrows its text.
pub struct Quote<'a> {
    text: &'a str,
}

impl<'a> Quote<'a> {
    pub fn new(text: &'a str) -> Quote<'a> {
        Quote { text }
    }

    /// Everything before the first full stop (the whole text when there is none).
    /// The result is tied to `'a` (the text), not to `&self`, so it may outlive the `Quote`.
    pub fn first_sentence(&self) -> &'a str {
        match self.text.find('.') {
            Some(i) => &self.text[..i],
            None => self.text,
        }
    }
}

/// Exercise 4: a tokenizer that hands out words borrowed from the original text.
pub struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Words<'a> {
        Words { rest: text }
    }

    pub fn next_word(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            self.rest = trimmed;
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

/// Exercise 5: a slice of references — the references inside live for `'a`.
pub fn longest_of<'a>(items: &[&'a str]) -> Option<&'a str> {
    let mut best = *items.first()?;
    for &item in items {
        if item.len() > best.len() {
            best = item;
        }
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_longer() {
        assert_eq!(longer("ab", "abc"), "abc");
        assert_eq!(longer("abc", "ab"), "abc");
        assert_eq!(longer("xy", "zw"), "xy");
        let outer = String::from("outer string");
        let result;
        {
            let inner = String::from("in");
            result = longer(outer.as_str(), inner.as_str()).len();
        }
        assert_eq!(result, 12);
    }

    #[test]
    fn ex2_longest_word() {
        assert_eq!(longest_word("a quick brown fox"), "quick");
        assert_eq!(longest_word("  spaced   out  "), "spaced");
        assert_eq!(longest_word(""), "");
    }

    #[test]
    fn ex3_quote_outlives_struct() {
        let text = String::from("Rust is fun. It is also strict.");
        let sentence;
        {
            let q = Quote::new(&text);
            sentence = q.first_sentence();
        } // q is gone, but `sentence` borrows from `text`, which is still alive
        assert_eq!(sentence, "Rust is fun");
        assert_eq!(Quote::new("no stop").first_sentence(), "no stop");
        assert_eq!(Quote::new("").first_sentence(), "");
    }

    #[test]
    fn ex4_words_hold_two_at_once() {
        let mut w = Words::new("  one two  three ");
        let a = w.next_word();
        let b = w.next_word(); // `a` is still alive: it does not borrow `w`
        assert_eq!(a, Some("one"));
        assert_eq!(b, Some("two"));
        assert_eq!(w.next_word(), Some("three"));
        assert_eq!(w.next_word(), None);
        assert_eq!(Words::new("   ").next_word(), None);
    }

    #[test]
    fn ex5_longest_of() {
        let a = String::from("pear");
        let b = String::from("banana");
        let picked;
        {
            let list = vec![a.as_str(), b.as_str(), "fig"];
            picked = longest_of(&list);
        } // the list is gone; the strings it pointed at are not
        assert_eq!(picked, Some("banana"));
        assert_eq!(longest_of(&[]), None);
        assert_eq!(longest_of(&["aa", "bb"]), Some("aa"));
    }
}
