//! Advanced lesson 06 — Unsafe Rust and FFI (solutions): raw pointers, `unsafe fn`, safe
//! wrappers around unsafe code, and calling C's `strlen` through `unsafe extern "C"`.
//! Every `unsafe` block carries a `// SAFETY:` comment that states why it is sound.

use std::ffi::{CString, c_char};
use std::slice;

unsafe extern "C" {
    /// C's `strlen`, already linked into every Rust program through the C library.
    pub unsafe fn strlen(s: *const c_char) -> usize;
}

/// Exercise 1: a safe `split_at_mut`. The borrow checker cannot see that the two halves do
/// not overlap, so build both slices from a raw pointer. Panic if `mid > len`.
pub fn my_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid out of range");
    let ptr = values.as_mut_ptr();
    // SAFETY: `ptr` points to `len` valid, initialised i32s that we hold a unique borrow of.
    // The two ranges [0, mid) and [mid, len) are in bounds (mid <= len) and do not overlap,
    // so the two &mut slices never alias.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// Exercise 2: the length of `text` as computed by C's `strlen`. Return `None` when the text
/// contains an interior NUL byte (a C string cannot hold one).
pub fn c_strlen(text: &str) -> Option<usize> {
    let c = CString::new(text).ok()?;
    // SAFETY: `c` is a valid NUL-terminated C string that outlives the call.
    Some(unsafe { strlen(c.as_ptr()) })
}

/// Exercise 3: add up the slice by walking a raw pointer.
pub fn sum_via_raw(values: &[i32]) -> i32 {
    let ptr = values.as_ptr();
    let mut total = 0;
    for i in 0..values.len() {
        // SAFETY: `i < values.len()`, so `ptr.add(i)` stays inside the slice, which is valid
        // and initialised for the whole call.
        total += unsafe { *ptr.add(i) };
    }
    total
}

/// Exercise 4a: read `*ptr.add(index)` without any check.
///
/// # Safety
/// `ptr.add(index)` must be in bounds of one allocated object, aligned, and point to an
/// initialised `i32`.
pub unsafe fn read_at(ptr: *const i32, index: usize) -> i32 {
    // SAFETY: the caller upholds the contract in the `# Safety` section above.
    unsafe { *ptr.add(index) }
}

/// Exercise 4b: the safe wrapper: `Some(value)` when `index` is in bounds, otherwise `None`.
/// Check the bounds yourself, then call `read_at`.
pub fn checked_read(values: &[i32], index: usize) -> Option<i32> {
    if index >= values.len() {
        return None;
    }
    // SAFETY: `index < values.len()`, so the pointer is in bounds of the slice, which is
    // aligned and initialised.
    Some(unsafe { read_at(values.as_ptr(), index) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_halves_are_independent() {
        let mut v = vec![1, 2, 3, 4, 5];
        let (a, b) = my_split_at_mut(&mut v, 2);
        a[0] = 10;
        b[0] = 30;
        assert_eq!(a.len(), 2);
        assert_eq!(b.len(), 3);
        assert_eq!(v, vec![10, 2, 30, 4, 5]);
    }

    #[test]
    fn split_at_the_edges() {
        let mut v = vec![1, 2, 3];
        let (a, b) = my_split_at_mut(&mut v, 0);
        assert!(a.is_empty());
        assert_eq!(b, &mut [1, 2, 3]);
        let (a, b) = my_split_at_mut(&mut v, 3);
        assert_eq!(a, &mut [1, 2, 3]);
        assert!(b.is_empty());
    }

    #[test]
    #[should_panic(expected = "mid out of range")]
    fn split_rejects_a_bad_midpoint() {
        let mut v = vec![1, 2];
        let _ = my_split_at_mut(&mut v, 3);
    }

    #[test]
    fn strlen_counts_bytes() {
        assert_eq!(c_strlen("hello"), Some(5));
        assert_eq!(c_strlen(""), Some(0));
        assert_eq!(c_strlen("héllo"), Some(6));
        assert_eq!(c_strlen("a\0b"), None);
    }

    #[test]
    fn raw_sum() {
        assert_eq!(sum_via_raw(&[1, 2, 3, 4]), 10);
        assert_eq!(sum_via_raw(&[]), 0);
    }

    #[test]
    fn checked_read_is_safe_to_call() {
        let v = [10, 20, 30];
        assert_eq!(checked_read(&v, 0), Some(10));
        assert_eq!(checked_read(&v, 2), Some(30));
        assert_eq!(checked_read(&v, 3), None);
        assert_eq!(checked_read(&[], 0), None);
    }
}
