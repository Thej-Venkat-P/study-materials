//! Advanced lesson 06 example — unsafe superpowers, raw pointers, a safe abstraction,
//! calling C functions that std already links, and exporting a Rust function with the C ABI.
//! Standard library only. Every `unsafe` block has a `// SAFETY:` comment.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin a06_unsafe_rust_and_ffi

use std::ffi::{CString, c_char, c_int, c_void};
use std::slice;

// Declarations of C functions from the C library that every Rust program already links.
// In edition 2024 an `extern` block must be written `unsafe extern`, and each item may be
// marked `safe` when calling it cannot cause undefined behaviour.
unsafe extern "C" {
    /// Absolute value: any `int` is a valid argument, so we may mark it `safe`.
    safe fn abs(x: c_int) -> c_int;
    /// Needs a valid NUL-terminated pointer, so it stays `unsafe` to call.
    unsafe fn strlen(s: *const c_char) -> usize;
    /// Sorts an array in place using a comparison callback written in Rust.
    unsafe fn qsort(
        base: *mut c_void,
        count: usize,
        size: usize,
        compare: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

/// Exporting a Rust function with the C calling convention and an unmangled name, so that
/// C, or Python's ctypes, could find it in a shared library. Edition 2024 spells the
/// attribute `#[unsafe(no_mangle)]` because a name clash can cause undefined behaviour.
#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: c_int, b: c_int) -> c_int {
    a + b
}

extern "C" fn compare_ints(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort calls us with pointers to two valid, aligned `i32` elements of the array.
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

/// An `unsafe fn` states a contract in its `# Safety` section instead of checking it.
///
/// # Safety
/// `ptr.add(index)` must point inside one allocated object to an initialised `i32`.
unsafe fn read_at(ptr: *const i32, index: usize) -> i32 {
    // SAFETY: the caller upholds the contract above.
    unsafe { *ptr.add(index) }
}

/// A safe abstraction over unsafe code: the borrow checker cannot see that the halves are
/// disjoint, but we can prove it.
fn split_at_mut_demo(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len);
    let ptr = values.as_mut_ptr();
    // SAFETY: both ranges are in bounds, do not overlap, and come from one unique borrow.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    println!("== 1. raw pointers: making them is safe, using them is not ==");
    let mut number = 5;
    let read_only = &number as *const i32;
    let read_write = &mut number as *mut i32;
    println!("  created two raw pointers without unsafe");
    // SAFETY: both pointers come from `number`, which is alive; no reference to it is used
    // while we read and write through the raw pointers.
    unsafe {
        *read_write += 10;
        println!("  read through the other pointer: {}", *read_only);
    }
    println!(
        "  a null pointer is_null() = {}",
        std::ptr::null::<i32>().is_null()
    );

    println!("== 2. an unsafe fn and its caller's promise ==");
    let data = [10, 20, 30];
    // SAFETY: index 2 is in bounds of `data`, which is initialised.
    println!("  read_at(data, 2) = {}", unsafe {
        read_at(data.as_ptr(), 2)
    });

    println!("== 3. a safe abstraction: split_at_mut ==");
    let mut v = [1, 2, 3, 4, 5];
    let (left, right) = split_at_mut_demo(&mut v, 2);
    left[0] = 100;
    right[0] = 300;
    println!("  after writing through both halves: {v:?}");

    println!("== 4. calling C ==");
    println!("  abs(-7) = {}", abs(-7));
    let text = CString::new("hello, C").unwrap();
    // SAFETY: `text` is a valid NUL-terminated string that lives past the call.
    let length = unsafe { strlen(text.as_ptr()) };
    println!("  strlen(\"hello, C\") = {length}");

    println!("== 5. passing a Rust callback to C ==");
    let mut numbers = [42, 7, 19, 3, 25];
    // SAFETY: the pointer and count describe `numbers` exactly, the element size matches
    // `i32`, and `compare_ints` reads two valid i32s as the callback contract requires.
    unsafe {
        qsort(
            numbers.as_mut_ptr() as *mut c_void,
            numbers.len(),
            size_of::<i32>(),
            compare_ints,
        );
    }
    println!("  qsort result: {numbers:?}");

    println!("== 6. exporting a Rust function ==");
    println!("  rust_add(2, 3) = {}", rust_add(2, 3));
    let as_c_pointer: extern "C" fn(c_int, c_int) -> c_int = rust_add;
    println!(
        "  through a C-ABI function pointer: {}",
        as_c_pointer(40, 2)
    );
}
