//! Intermediate lesson 01 example — generic functions, structs, enums, bounds, const generics.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i01_generics

use std::any::type_name;
use std::mem::size_of;

/// A generic function: works for any `T` that can be compared and copied.
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

/// A generic function that only needs to *name* its type.
fn describe<T>(_value: &T) -> &'static str {
    type_name::<T>()
}

/// A generic struct: one definition, many concrete types.
#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn swapped(self) -> Pair<T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// Methods that exist only for one concrete type.
impl Pair<f64> {
    fn sum(&self) -> f64 {
        self.first + self.second
    }
}

/// Two type parameters.
struct Labelled<L, V> {
    label: L,
    value: V,
}

/// A generic enum, like `Option<T>` and `Result<T, E>` from the standard library.
#[derive(Debug)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

/// Const generics: the *length* of the array is a parameter too.
fn sum_array<const N: usize>(values: [i32; N]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

struct Buffer<T, const N: usize> {
    data: [T; N],
}

fn main() {
    println!("== 1. a generic function, three types ==");
    println!("  largest of ints   = {}", largest(&[3, 9, 4]));
    println!("  largest of floats = {}", largest(&[1.5, -2.0, 0.25]));
    println!("  largest of chars  = {}", largest(&['x', 'b', 'z']));

    println!("== 2. the compiler fills in T ==");
    println!("  describe(&5)       = {}", describe(&5));
    println!("  describe(&5u8)     = {}", describe(&5u8));
    println!("  describe(&\"hi\")    = {}", describe(&"hi"));
    println!("  describe(&vec![1]) = {}", describe(&vec![1]));
    println!("  turbofish: {}", type_name::<Vec<f32>>());

    println!("== 3. generic structs ==");
    let ints = Pair {
        first: 1,
        second: 2,
    };
    let words = Pair {
        first: "left",
        second: "right",
    };
    println!("  before: {ints:?}");
    println!("  after swapped(): {:?}", ints.swapped());
    println!("  words swapped:   {:?}", words.swapped());
    let floats = Pair {
        first: 0.5,
        second: 0.25,
    };
    println!("  sum() exists only on Pair<f64>: {}", floats.sum());
    let tag = Labelled {
        label: "age",
        value: 30,
    };
    println!("  two parameters: {} = {}", tag.label, tag.value);

    println!("== 4. generic enums ==");
    let a: Either<i32, String> = Either::Left(7);
    let b: Either<i32, String> = Either::Right(String::from("seven"));
    println!("  {a:?} and {b:?}");
    let maybe: Option<u8> = Some(3);
    println!("  Option<T> is the same idea: {maybe:?}");

    println!("== 5. monomorphisation: separate machine code per type ==");
    println!("  size_of::<Pair<u8>>()  = {}", size_of::<Pair<u8>>());
    println!("  size_of::<Pair<u64>>() = {}", size_of::<Pair<u64>>());
    println!("  size_of::<Option<u8>>()  = {}", size_of::<Option<u8>>());
    println!("  size_of::<Option<&u8>>() = {}", size_of::<Option<&u8>>());

    println!("== 6. const generics ==");
    println!("  sum_array([1, 2, 3])    = {}", sum_array([1, 2, 3]));
    println!("  sum_array([10; 5])      = {}", sum_array([10; 5]));
    let buf = Buffer { data: [0u8; 16] };
    println!("  Buffer<u8, 16> holds {} bytes", buf.data.len());
    println!(
        "  size_of::<Buffer<u32, 4>>() = {}",
        size_of::<Buffer<u32, 4>>()
    );
}
