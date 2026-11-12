//! Lesson 09 example — enums with data, Option, match, guards, if let, let-else, while let, matches!.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 09_enums_and_pattern_matching

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(u8, u8, u8),
}

fn describe(msg: &Message) -> String {
    match msg {
        Message::Quit => String::from("quit"),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) => format!("write {text:?}"),
        Message::Color(r, g, b) => format!("colour #{r:02x}{g:02x}{b:02x}"),
    }
}

fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "positive even", // a guard adds a condition to a pattern
        1 | 3 | 5 | 7 | 9 => "small odd",
        _ => "large odd",
    }
}

fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let (left, right) = s.split_once(',')?; // `?` returns None early (lesson 11 explains it)
    let (Ok(a), Ok(b)) = (left.trim().parse(), right.trim().parse()) else {
        return None; // let-else: the else branch must leave the function
    };
    Some((a, b))
}

fn main() {
    println!("== 1. enums: one type, several shapes of data ==");
    let messages = [
        Message::Quit,
        Message::Move { x: 3, y: -4 },
        Message::Write(String::from("hi")),
        Message::Color(255, 128, 0),
    ];
    for m in &messages {
        println!("  {m:?} -> {}", describe(m));
    }

    println!("== 2. Option<T>: a value that might be missing ==");
    let names = ["ada", "grace"];
    let first: Option<&&str> = names.first();
    let none: Option<&&str> = names.get(9);
    println!("  first = {first:?}, get(9) = {none:?}");
    match names.get(1) {
        Some(name) => println!("  got {name}"),
        None => println!("  nothing there"),
    }
    println!("  unwrap_or: {}", names.get(9).copied().unwrap_or("nobody"));
    println!("  map: {:?}", names.first().map(|n| n.len()));

    println!("== 3. match: exhaustive, guards, ranges, bindings ==");
    for n in [-7, 0, 4, 7, 11] {
        println!("  classify({n}) = {}", classify(n));
    }
    let age = 42;
    match age {
        a @ 0..=17 => println!("  {a}: minor"),
        a @ 18..=64 => println!("  {a}: adult"),
        a => println!("  {a}: senior"),
    }
    let pair = (3, -3);
    match pair {
        (0, y) => println!("  on the y axis at {y}"),
        (x, 0) => println!("  on the x axis at {x}"),
        (x, y) if x == -y => println!("  opposites: {x} and {y}"),
        _ => println!("  somewhere else"),
    }

    println!("== 4. if let and let-else ==");
    let maybe: Option<i32> = Some(7);
    if let Some(n) = maybe {
        println!("  if let: got {n}");
    }
    println!("  parse_pair(\"3, 4\")  = {:?}", parse_pair("3, 4"));
    println!("  parse_pair(\"3;4\")   = {:?}", parse_pair("3;4"));
    println!("  parse_pair(\"3,x\")   = {:?}", parse_pair("3,x"));

    println!("== 5. while let and matches! ==");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("  popped {top}");
    }
    let m = Message::Move { x: 0, y: 0 };
    println!("  is a Move? {}", matches!(m, Message::Move { .. }));
    println!("  small number? {}", matches!(5, 1..=9));

    println!("== 6. Result is an enum too ==");
    for text in ["42", "forty-two"] {
        match text.parse::<i32>() {
            Ok(n) => println!("  {text:?} parsed to {n}"),
            Err(e) => println!("  {text:?} failed: {e}"),
        }
    }
}
