//! Lesson 01 example — the classic first program, plus a first look at variables and `println!`.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 01_why_rust_and_setup

fn main() {
    println!("Hello, world!");

    let language = "Rust";
    let first_stable_year = 2015;
    println!("{language} 1.0 was released in {first_stable_year}.");
}
