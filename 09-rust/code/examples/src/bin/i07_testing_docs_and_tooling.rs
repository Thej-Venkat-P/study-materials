//! Intermediate lesson 07 example — testing, docs and tooling.
//!
//! This file is a binary with a `#[cfg(test)]` module at the bottom. Two ways to run it:
//!     cargo run  -p examples --bin i07_testing_docs_and_tooling              # the tour below
//!     cargo test -p examples --bin i07_testing_docs_and_tooling              # the tests
//!
//! (A *library* crate would also run the `///` examples in its doc comments as tests; the
//! exercises and solutions crates in this workspace do exactly that.)

/// Returns `true` if `text` reads the same forwards and backwards, ignoring case and any
/// character that is not a letter or digit.
///
/// This `///` comment is **documentation**: `cargo doc` renders it as HTML.
fn is_palindrome(text: &str) -> bool {
    let cleaned: Vec<char> = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    cleaned.iter().eq(cleaned.iter().rev())
}

/// Splits `"key=value"` into its two parts.
///
/// # Errors
///
/// Returns a message if there is no `=` sign or the key is empty.
fn parse_pair(text: &str) -> Result<(&str, &str), String> {
    let (key, value) = text
        .split_once('=')
        .ok_or_else(|| format!("no '=' in {text:?}"))?;
    if key.is_empty() {
        return Err("empty key".to_string());
    }
    Ok((key, value))
}

/// Integer division that refuses to divide by zero by panicking with a clear message.
///
/// # Panics
///
/// Panics if `b` is zero.
fn divide(a: i32, b: i32) -> i32 {
    assert!(b != 0, "division by zero");
    a / b
}

fn main() {
    println!("== 1. a function we will test ==");
    for s in ["A man, a plan, a canal: Panama", "Rust"] {
        println!("  is_palindrome({s:?}) = {}", is_palindrome(s));
    }

    println!("== 2. assertions are ordinary macros ==");
    assert!(is_palindrome("level"));
    assert_eq!(divide(7, 2), 3);
    assert_ne!(divide(7, 2), 4);
    println!("  assert!, assert_eq!, assert_ne! all passed (they are silent when they pass)");

    println!("== 3. debug_assert! exists only in debug builds ==");
    println!("  cfg!(debug_assertions) = {}", cfg!(debug_assertions));
    println!(
        "  cfg!(test)             = {} (true only under cargo test)",
        cfg!(test)
    );

    println!("== 4. a Result a test could propagate with ? ==");
    println!(
        "  parse_pair(\"mode=fast\") = {:?}",
        parse_pair("mode=fast")
    );
    println!("  parse_pair(\"oops\")      = {:?}", parse_pair("oops"));
    println!("  parse_pair(\"=x\")        = {:?}", parse_pair("=x"));
    println!("== done: now run the tests with cargo test ==");
}

#[cfg(test)]
mod tests {
    use super::*; // pull in the parent module's items, private ones included

    #[test]
    fn palindromes_ignore_case_and_punctuation() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_palindrome(""));
        assert!(!is_palindrome("Rust"));
    }

    #[test]
    fn parse_pair_splits_on_the_first_equals() {
        assert_eq!(parse_pair("a=b=c"), Ok(("a", "b=c")));
    }

    #[test]
    fn parse_pair_rejects_bad_input() {
        assert!(parse_pair("no equals sign").is_err());
        assert_eq!(parse_pair("=x"), Err("empty key".to_string()));
    }

    #[test]
    fn a_test_may_return_a_result() -> Result<(), String> {
        let (key, value) = parse_pair("mode=fast")?; // `?` fails the test on Err
        assert_eq!((key, value), ("mode", "fast"));
        Ok(())
    }

    #[test]
    #[should_panic(expected = "division by zero")]
    fn dividing_by_zero_panics() {
        divide(1, 0);
    }

    #[test]
    #[ignore = "pretend this one is slow; run it with --ignored"]
    fn a_slow_test() {
        assert_eq!(divide(10, 5), 2);
    }
}
