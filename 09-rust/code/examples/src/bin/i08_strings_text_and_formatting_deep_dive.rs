//! Intermediate lesson 08 example — strings, text and formatting: bytes vs chars, slicing
//! rules, string and char methods, the formatting mini-language, `Display`, `FromStr` and
//! `Cow<str>`.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i08_strings_text_and_formatting_deep_dive

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Like `Point`, but it hands the finished text to `f.pad`, so width and alignment work.
struct PaddedPoint(Point);

impl fmt::Display for PaddedPoint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(&format!("({}, {})", self.0.x, self.0.y))
    }
}

// The fields are only ever shown through `Debug`, which the dead-code check ignores.
#[allow(dead_code)]
#[derive(Debug)]
struct Rgb(u8, u8, u8);

impl FromStr for Rgb {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix('#').ok_or("must start with '#'")?;
        if hex.len() != 6 {
            return Err(format!("expected 6 hex digits, got {}", hex.len()));
        }
        let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| e.to_string());
        Ok(Rgb(part(0)?, part(2)?, part(4)?))
    }
}

fn collapse_spaces(text: &str) -> Cow<'_, str> {
    if text.contains("  ") {
        Cow::Owned(text.split_whitespace().collect::<Vec<_>>().join(" "))
    } else {
        Cow::Borrowed(text)
    }
}

#[allow(clippy::ptr_arg)] // we inspect the Cow variant itself, not the text
fn kind<T: ?Sized + ToOwned>(c: &Cow<'_, T>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "Borrowed (no allocation)",
        Cow::Owned(_) => "Owned (allocated)",
    }
}

fn main() {
    println!("== 1. bytes, chars and what you see ==");
    for text in ["hello", "héllo", "नमस्ते", "😀"] {
        println!(
            "  {text:<8} bytes = {:>2}, chars = {}",
            text.len(),
            text.chars().count()
        );
    }
    let precomposed = "é"; // one code point, U+00E9
    let combining = "e\u{301}"; // 'e' followed by a combining accent
    println!(
        "  precomposed {:?} vs combining {:?}: look alike, chars = {} vs {}, equal = {}",
        precomposed,
        combining,
        precomposed.chars().count(),
        combining.chars().count(),
        precomposed == combining
    );
    println!("  bytes of \"hé\": {:?}", "hé".bytes().collect::<Vec<u8>>());
    println!(
        "  'A' is {} byte, 'é' is {} bytes, '€' is {} bytes, '😀' is {} bytes in UTF-8",
        'A'.len_utf8(),
        'é'.len_utf8(),
        '€'.len_utf8(),
        '😀'.len_utf8()
    );
    println!(
        "  'A' as u32 = {}, char::from_u32(233) = {:?}",
        'A' as u32,
        char::from_u32(233)
    );

    println!("== 2. slicing is by bytes, and must land on a boundary ==");
    let word = "héllo";
    println!("  &word[0..1] = {:?}", &word[0..1]);
    println!("  &word[0..3] = {:?}", &word[0..3]);
    println!(
        "  word.get(0..2) = {:?} (inside 'é': None, no panic)",
        word.get(0..2)
    );
    println!("  is_char_boundary(2) = {}", word.is_char_boundary(2));
    for (i, c) in word.char_indices() {
        print!("  [{i}:{c}]");
    }
    println!();
    let first_three: String = word.chars().take(3).collect();
    println!("  first three chars: {first_three}");
    println!("  nth char: {:?}", word.chars().nth(1));

    println!("== 3. String, &str and char methods ==");
    let line = "  Ada Lovelace, 1815  ";
    println!("  trim            = {:?}", line.trim());
    println!("  to_uppercase    = {:?}", line.trim().to_uppercase());
    println!(
        "  split(',')      = {:?}",
        line.trim().split(',').collect::<Vec<_>>()
    );
    println!(
        "  split_whitespace = {:?}",
        line.split_whitespace().collect::<Vec<_>>()
    );
    println!("  find(\"Love\")    = {:?}", line.find("Love"));
    println!(
        "  replace         = {:?}",
        line.trim().replace("Ada", "Augusta")
    );
    println!("  starts_with     = {}", line.trim().starts_with("Ada"));
    println!("  rsplit_once     = {:?}", line.trim().rsplit_once(' '));
    let mut s = String::from("rust");
    s.push('!');
    s.push_str(" fun");
    s.insert(0, '>');
    println!(
        "  built String    = {s:?}, capacity >= len: {}",
        s.capacity() >= s.len()
    );
    println!(
        "  repeat/join     = {} / {}",
        "ab".repeat(3),
        ["x", "y", "z"].join("-")
    );
    println!(
        "  char tests      = {} {} {:?} {:?}",
        'q'.is_alphabetic(),
        '7'.is_ascii_digit(),
        '7'.to_digit(10),
        char::from_digit(5, 10)
    );
    println!(
        "  reversed chars  = {}",
        "stressed".chars().rev().collect::<String>()
    );
    println!(
        "  lines           = {:?}",
        "one\ntwo\r\nthree".lines().collect::<Vec<_>>()
    );

    println!("== 4. the formatting mini-language ==");
    let (name, qty, price) = ("tea", 3, 4.5);
    println!("  [{name:>8}] [{name:<8}] [{name:^8}] [{name:*^8}]");
    println!("  [{qty:>5}] [{qty:<5}] [{qty:05}] [{qty:+}]");
    let half = 2.5;
    println!("  [{price:8.2}] [{price:<8.1}] [{half:.0}] [{price:e}]");
    println!(
        "  hex {0:x} {0:X} {0:#x} octal {0:o} binary {0:b} {0:#010b}",
        255
    );
    let width = 7;
    let digits = 3;
    let big = 7.89123;
    println!("  [{big:>width$.digits$}] [{:.*}]", 2, 1.23456);
    let (first, second) = ("a", "b");
    println!("  positional: {1} {0} {1}", first, second);
    println!("  escaped braces: {{ and }}");

    println!("== 5. Debug versus Display ==");
    let words = vec!["one", "two"];
    println!("  {{:?}} -> {words:?}");
    println!("  {{:#?}} ->\n{words:#?}");
    let quote = "say \"hi\"\n";
    println!("  string debug: {quote:?} / display: {quote}");
    println!("  Some(\"x\") debug: {:?}", Some("x"));

    println!("== 6. implementing Display ==");
    let p = Point { x: 3, y: -4 };
    println!("  p = {p}");
    println!("  to_string() length = {}", p.to_string().len());
    println!("  plain Display with width:  [{:>12}]", p);
    println!(
        "  using f.pad, width works:  [{:>12}]",
        PaddedPoint(Point { x: 3, y: -4 })
    );

    println!("== 7. parsing ==");
    println!("  \"42\".parse::<i32>()    = {:?}", "42".parse::<i32>());
    println!("  \" 42\".parse::<i32>()   = {:?}", " 42".parse::<i32>());
    println!("  \"4x\".parse::<i32>()    = {:?}", "4x".parse::<i32>());
    println!("  \"\".parse::<i32>()      = {:?}", "".parse::<i32>());
    println!("  \"300\".parse::<u8>()    = {:?}", "300".parse::<u8>());
    println!("  \"2.5e3\".parse::<f64>() = {:?}", "2.5e3".parse::<f64>());
    println!("  \"true\".parse::<bool>() = {:?}", "true".parse::<bool>());
    match "4x".parse::<i32>() {
        Ok(n) => println!("  parsed {n}"),
        Err(e) => println!("  error message: {e}"),
    }
    println!(
        "  \"#ff8800\".parse::<Rgb>() = {:?}",
        "#ff8800".parse::<Rgb>()
    );
    println!(
        "  \"ff8800\".parse::<Rgb>()  = {:?}",
        "ff8800".parse::<Rgb>()
    );
    println!(
        "  \"#ff88\".parse::<Rgb>()   = {:?}",
        "#ff88".parse::<Rgb>()
    );
    println!(
        "  \"#gg0000\".parse::<Rgb>() = {:?}",
        "#gg0000".parse::<Rgb>()
    );

    println!("== 8. Cow<str>: borrow when you can, allocate when you must ==");
    let tidy = collapse_spaces("already tidy");
    let messy = collapse_spaces("too   many    spaces");
    println!("  {:?} -> {}", &*tidy, kind(&tidy));
    println!("  {:?} -> {}", &*messy, kind(&messy));

    println!("== 9. raw strings, escapes and bytes ==");
    println!("  escapes: tab[\t] quote[\"] unicode[\u{1F600}] backslash[\\]");
    let raw = r#"C:\path\n "quoted""#;
    println!("  raw: {raw}");
    let bytes = b"hi!";
    println!("  byte string: {bytes:?}");
    println!(
        "  from_utf8(valid):   {:?}",
        String::from_utf8(vec![104, 105])
    );
    println!(
        "  from_utf8(invalid): {:?}",
        String::from_utf8(vec![0xff, 0xfe]).is_err()
    );
    println!(
        "  from_utf8_lossy:    {}",
        String::from_utf8_lossy(&[72, 0xff, 73])
    );
}
