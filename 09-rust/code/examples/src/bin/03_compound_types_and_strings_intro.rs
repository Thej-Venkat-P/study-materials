//! Lesson 03 example — tuples, arrays, slices, `String` vs `&str`, a first `Vec`, and formatting.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 03_compound_types_and_strings_intro

/// Takes a slice: works for arrays, parts of arrays and (later) vectors alike.
fn total(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

/// Takes a string slice: works for literals and for `String`s.
fn describe(text: &str) -> String {
    format!(
        "{text:?} has {} bytes and {} chars",
        text.len(),
        text.chars().count()
    )
}

fn main() {
    println!("1. Tuples: a fixed group of values, possibly of different types");
    let person = ("Ada", 36, 1.72);
    println!("  person = {person:?}");
    println!(
        "  name = {}, age = {}, height = {}",
        person.0, person.1, person.2
    );
    let (name, age, _height) = person; // destructuring
    println!("  destructured: {name} is {age}");
    let nothing = ();
    println!("  the empty tuple, called unit: {nothing:?}");

    println!("\n2. Arrays: fixed length, one type");
    let days = [31, 28, 31, 30];
    let zeros = [0; 6]; // six zeros
    let words: [&str; 3] = ["a", "b", "c"];
    println!("  days = {days:?} (length {})", days.len());
    println!("  zeros = {zeros:?}, words = {words:?}");
    println!("  days[1] = {}, days.get(10) = {:?}", days[1], days.get(10));
    println!("  array of i32 x 4 takes {} bytes", size_of::<[i32; 4]>());

    println!("\n3. Slices: a borrowed view into part of an array");
    let part = &days[1..3];
    println!("  &days[1..3] = {part:?}, length {}", part.len());
    println!(
        "  &days[..2] = {:?}, &days[2..] = {:?}",
        &days[..2],
        &days[2..]
    );
    println!(
        "  total of whole array = {}, of the slice = {}",
        total(&days),
        total(part)
    );

    println!("\n4. String vs &str");
    let literal: &str = "hello"; // text baked into the program
    let mut owned: String = String::from("hello"); // growable, owns its text
    owned.push_str(", world");
    owned.push('!');
    println!("  literal = {literal}, owned = {owned}");
    println!("  describe(literal) -> {}", describe(literal));
    println!("  describe(&owned)  -> {}", describe(&owned));
    let made = 42.to_string();
    let formatted = format!("{literal}-{made}");
    println!("  to_string -> {made:?}, format! -> {formatted:?}");

    println!("\n5. Everyday string operations");
    let line = "  Rust is fun  ";
    println!("  trim            = {:?}", line.trim());
    println!("  to_uppercase    = {:?}", line.trim().to_uppercase());
    println!("  contains(\"is\")  = {}", line.contains("is"));
    println!("  starts_with(\"Ru\") = {}", line.trim().starts_with("Ru"));
    println!(
        "  replace         = {:?}",
        line.trim().replace("fun", "great")
    );
    let parts: Vec<&str> = "a,b,c".split(',').collect();
    println!("  split(',')      = {parts:?}");
    println!(
        "  words           = {:?}",
        line.split_whitespace().collect::<Vec<_>>()
    );

    println!("\n6. Bytes vs characters");
    let accented = "héllo";
    println!("  {}", describe(accented));
    println!("  &accented[0..1] = {:?}", &accented[0..1]);
    println!("  chars: {:?}", accented.chars().collect::<Vec<_>>());
    println!("  nth char: {:?}", accented.chars().nth(1));

    println!("\n7. A first look at Vec, the growable list");
    let mut scores = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);
    println!("  scores = {scores:?}, length {}", scores.len());
    println!(
        "  scores[0] = {}, scores.get(5) = {:?}",
        scores[0],
        scores.get(5)
    );
    println!("  pop -> {:?}, now {scores:?}", scores.pop());
    let squares = vec![1, 4, 9, 16];
    println!(
        "  vec! macro: {squares:?}, contains 9? {}",
        squares.contains(&9)
    );

    println!("\n8. Formatting with println!");
    let value = 12.34567;
    println!("  [{:>8}] right-aligned", "abc");
    println!("  [{:<8}] left-aligned", "abc");
    println!("  [{:^8}] centred", "abc");
    println!("  [{:08.3}] zero-padded, 3 decimals", value);
    println!("  [{:+}] with sign, [{:x}] hex, [{:b}] binary", 5, 255, 5);
    println!(
        "  [{value:.2}] two decimals, [{:>w$}] width from a variable",
        7,
        w = 4
    );
    println!("  pretty debug: {:#?}", (1, "two"));
}
