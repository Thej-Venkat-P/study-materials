//! Lesson 02 example — variables, mutability, shadowing, constants, scalar types and `as` casts.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin 02_variables_types_and_mutability

/// A constant: always immutable, the type is mandatory, usable anywhere in the program.
const SECONDS_PER_DAY: u32 = 24 * 60 * 60;
/// A `static` is one fixed place in memory that lives for the whole program.
static LANGUAGE: &str = "Rust";

fn main() {
    println!("1. let is immutable by default; mut opts in");
    let apples = 3;
    let mut oranges = 3;
    oranges += 1;
    println!("  apples = {apples}, oranges = {oranges}");

    println!("\n2. Shadowing: a new variable with the same name");
    let spaces = "   ";
    let spaces = spaces.len(); // a different type, same name
    println!("  the text had {spaces} spaces");
    let x = 5;
    {
        let x = x * 2; // shadows only inside this block
        println!("  inner x = {x}");
    }
    println!("  outer x = {x}");

    println!("\n3. Constants and statics");
    println!("  a day has {SECONDS_PER_DAY} seconds; language = {LANGUAGE}");

    println!("\n4. Integer types and their ranges");
    println!("  i8   {} .. {}", i8::MIN, i8::MAX);
    println!("  u8   {} .. {}", u8::MIN, u8::MAX);
    println!("  i32  {} .. {}", i32::MIN, i32::MAX);
    println!("  u64  {} .. {}", u64::MIN, u64::MAX);
    println!("  usize is {} bits wide on this machine", usize::BITS);
    println!(
        "  literals: {} {} {} {} {}",
        1_000_000, 0xff, 0o77, 0b1010, b'A'
    );

    println!("\n5. Overflow is explicit: four ways to ask for what you mean");
    let level: u8 = 250;
    println!("  250 + 10 wrapping   = {}", level.wrapping_add(10));
    println!("  250 + 10 saturating = {}", level.saturating_add(10));
    println!("  250 + 10 checked    = {:?}", level.checked_add(10));
    println!("  250 +  5 checked    = {:?}", level.checked_add(5));
    println!("  250 + 10 overflowing = {:?}", level.overflowing_add(10));

    println!("\n6. Floats");
    let sum = 0.1 + 0.2;
    println!("  0.1 + 0.2 = {sum}  (equal to 0.3? {})", sum == 0.3);
    println!("  1.0 / 0.0 = {}", 1.0_f64 / 0.0);
    let nan = f64::NAN;
    let other_nan = f64::NAN;
    println!("  NaN == NaN? {}", nan == other_nan);
    println!(
        "  f32 sees {}, f64 sees {}",
        0.1_f32 + 0.2_f32,
        0.1_f64 + 0.2
    );

    println!("\n7. Integer division and remainder");
    println!("  7 / 2 = {}, -7 / 2 = {}", 7 / 2, -7 / 2);
    println!("  7 % 3 = {}, -7 % 3 = {}", 7 % 3, -7 % 3);
    println!("  (-7).rem_euclid(3) = {}", (-7_i32).rem_euclid(3));

    println!("\n8. bool and char");
    let crab = '🦀';
    let letter = 'a';
    println!(
        "  {crab} is one char but {} bytes in UTF-8",
        crab.len_utf8()
    );
    println!(
        "  size of a char = {} bytes, of a bool = {} byte",
        size_of::<char>(),
        size_of::<bool>()
    );
    println!(
        "  letter as u8 = {}, 98 as char = {}",
        letter as u8, 98_u8 as char
    );
    println!("  'é'.is_alphabetic() = {}", 'é'.is_alphabetic());

    println!("\n9. Annotations and inference");
    let n = 42; // inferred: i32
    let big: u64 = 10_000_000_000; // annotation
    let parsed = "17".parse::<i32>().unwrap(); // "turbofish" tells parse the target
    let ratio: f32 = 2.5;
    println!("  n = {n}, big = {big}, parsed = {parsed}, ratio = {ratio}");

    println!("\n10. `as` casts never fail, but they can change the value");
    let wide: i32 = 300;
    let negative: i32 = -1;
    let pi = 3.99_f64;
    let huge = 1e10_f64;
    println!("  300 as u8      = {}", wide as u8);
    println!("  -1 as u32      = {}", negative as u32);
    println!("  3.99 as i32    = {}", pi as i32);
    println!("  -3.99 as i32   = {}", -pi as i32);
    println!("  1e10 as i32    = {}", huge as i32);
    println!("  NaN as i32     = {}", nan as i32);
    println!("  i64::from(7i32) = {}", i64::from(7_i32));
    println!(
        "  u8::try_from(300).is_err() = {}",
        u8::try_from(300_i32).is_err()
    );
}
