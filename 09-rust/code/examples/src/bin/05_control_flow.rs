//! Lesson 05 example — `if` as an expression, loops, ranges, break values, labels, first `match`.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 05_control_flow

fn main() {
    println!("== 1. if is an expression ==");
    let temperature = 31;
    let feel = if temperature > 30 { "hot" } else { "mild" };
    println!("  {temperature} degrees feels {feel}");
    let grade = |score: u32| {
        if score >= 90 {
            'A'
        } else if score >= 80 {
            'B'
        } else {
            'C'
        }
    };
    println!("  grades: {} {} {}", grade(95), grade(85), grade(40));

    println!("== 2. loop with a break value ==");
    let mut tries = 0;
    let found = loop {
        tries += 1;
        if tries * tries > 50 {
            break tries; // the loop evaluates to this value
        }
    };
    println!("  first number whose square exceeds 50: {found}");

    println!("== 3. while ==");
    let mut n = 27u32;
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    println!("  Collatz steps from 27 down to 1: {steps}");

    println!("== 4. for and ranges ==");
    let mut exclusive = Vec::new();
    for i in 0..5 {
        exclusive.push(i);
    }
    let inclusive: Vec<i32> = (1..=5).collect();
    let countdown: Vec<i32> = (1..=5).rev().collect();
    let evens: Vec<i32> = (0..=10).step_by(2).collect();
    println!("  0..5      -> {exclusive:?}");
    println!("  1..=5     -> {inclusive:?}");
    println!("  rev       -> {countdown:?}");
    println!("  step_by 2 -> {evens:?}");
    println!(
        "  len of 3..8 = {}, empty 5..5 = {}",
        (3..8).len(),
        (5..5).is_empty()
    );

    println!("== 5. for over a collection ==");
    let words = ["rust", "python", "c"];
    for word in words {
        println!("  {word} has {} letters", word.len());
    }
    for (index, word) in words.iter().enumerate() {
        println!("  #{index}: {word}");
    }

    println!("== 6. break, continue and labels ==");
    let mut odd_sum = 0;
    for i in 1..=9 {
        if i % 2 == 0 {
            continue;
        }
        odd_sum += i;
    }
    println!("  sum of odd numbers up to 9: {odd_sum}");
    let mut pair = None;
    'outer: for a in 1..10 {
        for b in a..10 {
            if a * b == 42 {
                pair = Some((a, b));
                break 'outer; // leaves BOTH loops
            }
        }
    }
    println!("  first pair with product 42: {pair:?}");

    println!("== 7. a first look at match ==");
    for roll in [1, 4, 6, 9] {
        let text = match roll {
            1 => "one",
            2..=5 => "a few",
            6 => "six",
            _ => "something else",
        };
        println!("  roll {roll}: {text}");
    }
}
