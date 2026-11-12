//! Lesson 01 example — your first Rust program: printing, placeholders, build profiles,
//! and a first taste of the safety checks Rust gives you for free.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 01_why_rust_and_setup
//!     cargo run -p examples --bin 01_why_rust_and_setup --release   # optimised build

fn main() {
    println!("1. Hello, world");
    println!("  Hello, world!");

    println!("\n2. println! fills {{}} placeholders");
    let language = "Rust";
    let first_stable_year = 2015;
    println!("  {language} 1.0 was released in {first_stable_year}.");
    println!("  {} + {} = {}", 2, 3, 2 + 3);
    println!("  Debug format of a list: {:?}", [1, 2, 3]);

    println!("\n3. Which build profile produced this binary?");
    // `cfg!(debug_assertions)` is true in the default `dev` profile and false with `--release`.
    let profile = if cfg!(debug_assertions) {
        "dev (unoptimised, extra checks)"
    } else {
        "release (optimised)"
    };
    println!("  built with the {profile} profile");

    println!("\n4. A taste of safety: no reading past the end of a list");
    let primes = [2, 3, 5, 7];
    println!("  primes = {primes:?}, length {}", primes.len());
    println!("  primes.get(2)  = {:?}", primes.get(2));
    println!(
        "  primes.get(10) = {:?}  <- \"nothing there\", not random memory",
        primes.get(10)
    );
}
