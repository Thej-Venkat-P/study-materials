//! Intermediate lesson 03 example — lifetime annotations, elision, structs that borrow, 'static.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i03_lifetimes

/// `'a` names "how long the borrowed data is valid". Both inputs and the output share it:
/// the result is valid only as long as BOTH inputs are.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// Two different lifetimes (`y` gets its own, elided one): the result borrows only from `x`, so `y` may die earlier.
fn first_of<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

/// No annotations needed: one input reference, so elision gives the output the same lifetime.
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

/// A struct holding a reference needs a lifetime parameter.
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    /// Elision rule 3: with `&self`, the output gets the lifetime of `self`.
    fn announce(&self, note: &str) -> &str {
        println!("  note: {note}");
        self.part
    }

    /// Explicit: the result is tied to the TEXT, so it may outlive the Excerpt.
    fn part(&self) -> &'a str {
        self.part
    }
}

/// A word splitter that hands out words borrowed from the original text.
struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(' ').unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

fn greeting() -> &'static str {
    "hello" // string literals live for the whole program
}

fn main() {
    println!("== 1. one lifetime shared by inputs and output ==");
    let a = String::from("a long string");
    let result;
    {
        let b = String::from("short");
        result = longest(a.as_str(), b.as_str()).to_string(); // copy out while b is alive
    }
    println!("  longest = {result}");

    println!("== 2. two lifetimes ==");
    let keeper = String::from("keeper");
    let picked;
    {
        let temp = String::from("temporary");
        picked = first_of(keeper.as_str(), temp.as_str());
    } // temp is dropped here, `picked` does not borrow from it
    println!("  picked = {picked}");

    println!("== 3. elision ==");
    let sentence = String::from("lifetimes are names for scopes");
    println!("  first_word = {}", first_word(&sentence));

    println!("== 4. a struct that borrows ==");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap_or("");
    let kept: &str;
    {
        let ex = Excerpt {
            part: first_sentence,
        };
        println!("  announce -> {}", ex.announce("reading"));
        kept = ex.part();
    } // the Excerpt is gone...
    println!("  ...but the text it pointed at is still usable: {kept}");

    println!("== 5. handing out several borrows from one parser ==");
    let mut words = Words {
        rest: "one two three",
    };
    let w1 = words.next_word();
    let w2 = words.next_word(); // w1 is still alive: it borrows the TEXT, not `words`
    println!("  {w1:?} and {w2:?}, next: {:?}", words.next_word());

    println!("== 6. 'static ==");
    let g: &'static str = greeting();
    println!("  {g} (a literal is baked into the program, it never dangles)");
    let owned = String::from("owned");
    let r: &str = &owned;
    println!("  a borrow of a local String is NOT 'static: {r}");
}
