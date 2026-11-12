//! Lesson 07 example — shared and mutable references, the borrowing rules, slices.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 07_references_and_borrowing

fn length_of(s: &str) -> usize {
    s.len()
}

fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

fn main() {
    println!("== 1. shared references: borrow without taking ownership ==");
    let text = String::from("hello");
    let n = length_of(&text); // lend `text`; we still own it
    println!("  length_of(&text) = {n}, text is still usable: {text}");
    let r1 = &text;
    let r2 = &text;
    println!("  two readers at once: {r1} and {r2}");
    println!("  both point at the same String: {}", std::ptr::eq(r1, r2));

    println!("== 2. mutable references: one writer ==");
    let mut greeting = String::from("hello");
    add_exclaim(&mut greeting);
    add_exclaim(&mut greeting);
    println!("  after two calls: {greeting}");
    let w = &mut greeting;
    w.push('?');
    // `*w` follows the reference to the String itself.
    println!("  through the reference: {} (len {})", *w, w.len());
    println!("  the owner is usable again once the last use of `w` is over: {greeting}");

    println!("== 3. non-lexical lifetimes: a borrow lasts until its LAST use ==");
    let mut scores = vec![10, 20, 30];
    let first = &scores[0];
    println!("  first = {first}"); // last use of `first`
    scores.push(40); // fine: the shared borrow is already over
    println!("  scores = {scores:?}");

    println!("== 4. a reference is a pointer, `*` follows it ==");
    let mut x = 5;
    let rx = &mut x;
    *rx += 10;
    println!("  x = {x}");
    let big = &x;
    let also_big = &x;
    println!("  {} == {}: {}", big, also_big, big == also_big);

    println!("== 5. slices are borrowed windows ==");
    let sentence = String::from("borrow checker rocks");
    let word = first_word(&sentence);
    let tail = &sentence[7..];
    println!("  first_word = {word:?}, tail = {tail:?}");
    let numbers = [1, 2, 3, 4, 5, 6];
    println!("  sum of all   = {}", sum(&numbers));
    println!("  sum of [1..4] = {}", sum(&numbers[1..4]));
    let (left, right) = numbers.split_at(2);
    println!("  split_at(2)  -> {left:?} | {right:?}");

    println!("== 6. mutable slices: edit part of a vector in place ==");
    let mut data = vec![1, 2, 3, 4, 5];
    for item in &mut data[2..] {
        *item *= 10;
    }
    println!("  data = {data:?}");
    let (a, b) = data.split_at_mut(2);
    a[0] = b[0]; // two non-overlapping mutable borrows are fine
    println!("  data = {data:?}");
}
