//! Lesson 06 example — ownership: moves, clones, copies, functions and drop.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 06_ownership

/// A value that announces when it is dropped (freed), so we can *see* ownership at work.
/// (Structs and the `Drop` trait get full lessons later; here, just watch when "dropping" prints.)
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    dropping {}", self.0);
    }
}

fn takes_ownership(s: String) {
    println!("  takes_ownership got {s:?} — it is dropped when this function ends");
}

fn gives_back(s: String) -> String {
    let mut s = s; // we own it, so we may make it mutable
    s.push_str(" (returned)");
    s // ownership moves back to the caller
}

fn makes_copy(n: i32) {
    println!("  makes_copy got {n}; the caller still has its own copy");
}

fn main() {
    println!("1. Copy types: integers are copied, both names stay usable");
    let a = 5;
    let b = a;
    println!("  a = {a}, b = {b}");

    println!("\n2. Move: assigning a String transfers ownership");
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved into s2; using s1 now would be compile error E0382
    println!("  s2 = {s2:?} (s1 can no longer be used)");

    println!("\n3. Clone: an explicit deep copy — two separate heap buffers");
    let s3 = s2.clone();
    println!("  s2 = {s2:?} at heap address {:p}", s2.as_ptr());
    println!("  s3 = {s3:?} at heap address {:p}", s3.as_ptr());
    println!(
        "  same text, different buffers: {}",
        s2.as_ptr() != s3.as_ptr()
    );

    println!("\n4. Ownership through functions");
    takes_ownership(s3); // s3 moves into the function
    let back = gives_back(String::from("a value"));
    println!("  got back {back:?}");
    let n = 42;
    makes_copy(n);
    println!("  n is still {n}");

    println!("\n5. Drop: values are freed at the end of their scope, in reverse order");
    {
        let _first = Noisy("first");
        let _second = Noisy("second");
        println!("  inner scope ends now:");
    }
    println!("  …and memory was freed without a garbage collector");

    println!("\n6. Moving into a collection, and consuming it");
    let words = vec![
        String::from("own"),
        String::from("move"),
        String::from("drop"),
    ];
    let mut total = 0;
    for w in words {
        // `for w in words` takes each String by value: the Vec is consumed
        total += w.len();
    }
    println!("  total letters = {total} (the vector `words` was moved into the loop)");
}
