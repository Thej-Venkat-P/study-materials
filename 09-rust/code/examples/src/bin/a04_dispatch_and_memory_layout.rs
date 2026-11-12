//! Advanced lesson 04 example — static vs dynamic dispatch, fat pointers, and measured
//! sizes: niche optimisation, enum layout, `repr(C)` and zero-sized types.
//!
//! The sizes printed here are for a 64-bit target. The layout of `repr(Rust)` types is NOT
//! guaranteed by the language: other compiler versions or targets may print other numbers.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a04_dispatch_and_memory_layout

use std::fmt::Debug;
use std::marker::PhantomData;
use std::mem::{align_of, offset_of, size_of, size_of_val};
use std::num::NonZeroU32;
use std::rc::Rc;

trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
}

/// Static dispatch: the compiler makes one copy per concrete `T` (monomorphisation).
fn area_static<T: Shape>(shape: &T) -> f64 {
    shape.area()
}

/// Dynamic dispatch: one copy; the method is looked up in a vtable at run time.
fn area_dyn(shape: &dyn Shape) -> f64 {
    shape.area()
}

#[allow(dead_code)]
struct Reordered {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
#[repr(C)]
struct CLayout {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
enum Direction {
    North,
    South,
    East,
    West,
}

#[allow(dead_code)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

struct Marker;

#[allow(dead_code)]
struct Typed<T> {
    id: u32,
    _kind: PhantomData<T>,
}

fn main() {
    println!("== 1. static and dynamic dispatch ==");
    let circle = Circle(2.0);
    let rect = Rect(2.0, 3.0);
    println!(
        "  static: {} and {}",
        area_static(&circle),
        area_static(&rect)
    );
    println!("  dyn:    {} and {}", area_dyn(&circle), area_dyn(&rect));
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Rect(2.0, 5.0))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!(
        "  mixed list of {} shapes, total area {}",
        shapes.len(),
        total
    );

    println!("== 2. thin and fat pointers ==");
    println!("  usize           = {} bytes", size_of::<usize>());
    println!("  &u8             = {} bytes", size_of::<&u8>());
    println!(
        "  &[u8]           = {} bytes (pointer + length)",
        size_of::<&[u8]>()
    );
    println!("  &str            = {} bytes", size_of::<&str>());
    println!(
        "  &dyn Shape      = {} bytes (pointer + vtable)",
        size_of::<&dyn Shape>()
    );
    println!("  Box<dyn Shape>  = {} bytes", size_of::<Box<dyn Shape>>());
    println!("  Box<i32>        = {} bytes", size_of::<Box<i32>>());
    println!("  Rc<i32>         = {} bytes", size_of::<Rc<i32>>());
    println!(
        "  String / Vec<u8> = {} / {} bytes (pointer, capacity, length)",
        size_of::<String>(),
        size_of::<Vec<u8>>()
    );
    let as_dyn: [&dyn Shape; 2] = [&circle, &rect];
    println!(
        "  size_of_val through a vtable: Circle {} bytes, Rect {} bytes",
        size_of_val(as_dyn[0]),
        size_of_val(as_dyn[1])
    );
    let dbg: &dyn Debug = &"hello";
    println!(
        "  size_of_val(&dyn Debug holding a &str) = {}",
        size_of_val(dbg)
    );

    println!("== 3. field order: repr(Rust) versus repr(C) ==");
    println!(
        "  struct {{ u8, u32, u8 }}: repr(Rust) size {}, align {}",
        size_of::<Reordered>(),
        align_of::<Reordered>()
    );
    println!(
        "  same with repr(C)      : size {}, align {}",
        size_of::<CLayout>(),
        align_of::<CLayout>()
    );
    println!(
        "  repr(C) offsets: a = {}, b = {}, c = {}",
        offset_of!(CLayout, a),
        offset_of!(CLayout, b),
        offset_of!(CLayout, c)
    );

    println!("== 4. niche optimisation ==");
    println!(
        "  Option<&i32>      = {} bytes (same as &i32 = {})",
        size_of::<Option<&i32>>(),
        size_of::<&i32>()
    );
    println!(
        "  Option<Box<i32>>  = {} bytes",
        size_of::<Option<Box<i32>>>()
    );
    println!(
        "  Option<NonZeroU32> = {} bytes, Option<u32> = {} bytes",
        size_of::<Option<NonZeroU32>>(),
        size_of::<Option<u32>>()
    );
    println!(
        "  Option<bool>      = {} byte, Option<char> = {} bytes",
        size_of::<Option<bool>>(),
        size_of::<Option<char>>()
    );
    println!(
        "  Option<String>    = {} bytes (String is {})",
        size_of::<Option<String>>(),
        size_of::<String>()
    );

    println!("== 5. enum layout ==");
    println!(
        "  Direction (4 unit variants) = {} byte",
        size_of::<Direction>()
    );
    println!(
        "  Message {{ Quit, Move{{i32,i32}}, Write(String) }} = {} bytes",
        size_of::<Message>()
    );
    println!(
        "  Result<u8, u8> = {} bytes, Option<u64> = {} bytes",
        size_of::<Result<u8, u8>>(),
        size_of::<Option<u64>>()
    );

    println!("== 6. zero-sized types ==");
    println!(
        "  () = {}, Marker = {}, [u8; 0] = {}",
        size_of::<()>(),
        size_of::<Marker>(),
        size_of::<[u8; 0]>()
    );
    println!(
        "  PhantomData<String> = {}",
        size_of::<PhantomData<String>>()
    );
    println!(
        "  Typed<String> = {} bytes (same as u32 = {})",
        size_of::<Typed<String>>(),
        size_of::<u32>()
    );
}
