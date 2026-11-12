//! Intermediate lesson 04 example — closures: syntax, capture modes, Fn/FnMut/FnOnce,
//! returning closures, and a first look at `move` with threads.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i04_closures

use std::mem::size_of_val;
use std::thread;

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn call_twice<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

/// A boxed closure type, named once so signatures stay readable.
type Op = Box<dyn Fn(i32) -> i32>;

fn lookup(key: &str) -> Option<String> {
    if key == "a" {
        Some(String::from("found"))
    } else {
        None
    }
}

struct Person {
    name: &'static str,
    age: u32,
}

fn main() {
    println!("== 1. closure syntax ==");
    let add = |a, b| a + b; // types inferred from the first use
    let add_typed = |a: i32, b: i32| -> i32 { a + b };
    let square = |x: i32| x * x;
    println!("  add(2, 3) = {}", add(2, 3));
    println!("  add_typed(4, 5) = {}", add_typed(4, 5));
    println!("  square(7) = {}", square(7));
    println!(
        "  as an argument: apply(|x| x + 100, 1) = {}",
        apply(|x| x + 100, 1)
    );

    println!("== 2. capture by shared reference ==");
    let name = String::from("Ada");
    let greet = || println!("  hello, {name}");
    greet();
    greet();
    println!("  `name` is still ours: {name}");

    println!("== 3. capture by mutable reference ==");
    let mut count = 0;
    let mut inc = || count += 1;
    inc();
    inc();
    call_twice(&mut inc); // FnMut: lend the closure out mutably
    println!("  count after four calls = {count}");

    println!("== 4. capture by move ==");
    let text = String::from("moved in");
    let consume = move || text.len();
    println!("  consume() = {}, again = {}", consume(), consume());
    let n = 10;
    let uses_n = move || n * 2; // i32 is Copy: the closure gets a copy
    println!(
        "  n is still usable after a move closure: {} / {}",
        n,
        uses_n()
    );

    println!("== 5. Fn, FnMut, FnOnce ==");
    let owned = String::from("handed over");
    let give_away = move || owned; // returns the captured String: can run only once
    println!("  run_once -> {}", run_once(give_away));
    let mut log = Vec::new();
    let mut push_log = |s: &str| log.push(s.to_string());
    push_log("a");
    push_log("b");
    println!("  log = {log:?}");

    println!("== 6. returning closures ==");
    let add5 = make_adder(5);
    let add10 = make_adder(10);
    println!("  add5(1) = {}, add10(1) = {}", add5(1), add10(1));
    let mut c1 = make_counter();
    let mut c2 = make_counter();
    println!("  counters: {} {} {} | other: {}", c1(), c1(), c1(), c2());
    let ops: Vec<(&str, Op)> = vec![
        ("double", Box::new(|x| x * 2)),
        ("negate", Box::new(|x| -x)),
        ("add 7", Box::new(|x| x + 7)),
    ];
    for (label, op) in &ops {
        println!("  {label}(6) = {}", op(6));
    }

    println!("== 7. closures in the standard library ==");
    let mut people = [
        Person {
            name: "Cleo",
            age: 41,
        },
        Person {
            name: "Bo",
            age: 29,
        },
        Person {
            name: "Al",
            age: 35,
        },
    ];
    people.sort_by_key(|p| p.age);
    let names: Vec<&str> = people.iter().map(|p| p.name).collect();
    println!("  sorted by age: {names:?}");
    let missing = lookup("zz");
    println!(
        "  unwrap_or_else: {}",
        missing.unwrap_or_else(|| String::from("computed only when needed"))
    );
    let mut nums = vec![1, 2, 3, 4, 5, 6];
    nums.retain(|n| n % 2 == 0);
    println!("  retain evens: {nums:?}");

    println!("== 8. closures are plain structs: zero cost ==");
    let nothing = || 1;
    let one_i32 = 5;
    let with_i32 = move || one_i32;
    let one_str = String::from("x");
    let with_string = move || one_str.len();
    println!(
        "  size of a closure capturing nothing:    {}",
        size_of_val(&nothing)
    );
    println!(
        "  size of a closure capturing an i32:     {}",
        size_of_val(&with_i32)
    );
    println!(
        "  size of a closure capturing a String:   {}",
        size_of_val(&with_string)
    );
    let _ = (nothing(), with_i32(), with_string());

    println!("== 9. move into a thread (preview) ==");
    let words = String::from("one two three");
    let handle = thread::spawn(move || {
        // `words` was moved into the thread: nobody else can touch it
        words.split(' ').count()
    });
    println!("  the thread returned {}", handle.join().unwrap());
}
