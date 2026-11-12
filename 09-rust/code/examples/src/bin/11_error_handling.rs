//! Lesson 11 example — Result, unwrap/expect, the `?` operator, custom error types, From.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 11_error_handling

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// A custom error: an enum with one variant per thing that can go wrong.
#[derive(Debug)]
enum AgeError {
    NotANumber(ParseIntError),
    TooYoung(u32),
    TooOld(u32),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber(e) => write!(f, "not a number ({e})"),
            AgeError::TooYoung(n) => write!(f, "{n} is too young (minimum 18)"),
            AgeError::TooOld(n) => write!(f, "{n} is too old (maximum 120)"),
        }
    }
}

impl Error for AgeError {} // all methods have defaults; Debug + Display are the requirements

// `?` uses this conversion automatically when the error types differ.
impl From<ParseIntError> for AgeError {
    fn from(e: ParseIntError) -> Self {
        AgeError::NotANumber(e)
    }
}

fn parse_age(text: &str) -> Result<u32, AgeError> {
    let age: u32 = text.trim().parse()?; // ParseIntError -> AgeError via From
    if age < 18 {
        return Err(AgeError::TooYoung(age));
    }
    if age > 120 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}

fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?; // on Err: return it from add_strings right here
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn first_number(items: &[&str]) -> Result<i32, String> {
    let first = items.first().ok_or("the list is empty")?; // Option -> Result
    first
        .parse::<i32>()
        .map_err(|e| format!("bad number {first:?}: {e}"))
}

// Different error types behind one box: handy in main-like functions (`dyn` is a later lesson).
fn run(a: &str, b: &str) -> Result<i32, Box<dyn Error>> {
    let age = parse_age(a)?; // AgeError -> Box<dyn Error>
    let n: i32 = b.parse()?; // ParseIntError -> Box<dyn Error>
    Ok(age as i32 + n)
}

fn main() {
    println!("== 1. Result<T, E> is an enum: Ok or Err ==");
    for text in ["42", "forty-two", ""] {
        match text.parse::<i32>() {
            Ok(n) => println!("  {text:?} -> Ok({n})"),
            Err(e) => println!("  {text:?} -> Err({e})"),
        }
    }

    println!("== 2. getting the value out ==");
    let good: Result<i32, ParseIntError> = "7".parse();
    let bad: Result<i32, ParseIntError> = "x".parse();
    println!(
        "  unwrap_or: {} and {}",
        good.clone().unwrap_or(0),
        bad.clone().unwrap_or(0)
    );
    println!("  ok(): {:?} and {:?}", good.clone().ok(), bad.clone().ok());
    println!("  map: {:?}", good.clone().map(|n| n * 6));
    println!("  is_ok / is_err: {} {}", good.is_ok(), bad.is_err());
    println!("  unwrap() on Ok: {}", good.unwrap());

    println!("== 3. the ? operator ==");
    println!(
        "  add_strings(\"20\", \"22\") = {:?}",
        add_strings("20", "22")
    );
    println!(
        "  add_strings(\"20\", \"x\")  = {:?}",
        add_strings("20", "x")
    );
    println!("  first_number(&[]) = {:?}", first_number(&[]));
    println!("  first_number(&[\"9\"]) = {:?}", first_number(&["9"]));
    println!("  first_number(&[\"z\"]) = {:?}", first_number(&["z"]));

    println!("== 4. a custom error type ==");
    for text in ["30", " 17 ", "200", "abc"] {
        match parse_age(text) {
            Ok(age) => println!("  {text:?} -> valid age {age}"),
            Err(e) => println!("  {text:?} -> error: {e}  |  debug: {e:?}"),
        }
    }

    println!("== 5. Box<dyn Error> accepts any error ==");
    println!("  {:?}", run("30", "5").map_err(|e| e.to_string()));
    println!("  {:?}", run("10", "5").map_err(|e| e.to_string()));
    println!("  {:?}", run("30", "q").map_err(|e| e.to_string()));
}
