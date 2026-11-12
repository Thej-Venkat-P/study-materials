//! Lesson i04 — Closures (exercises). Replace each `todo!()`, then run
//! `cargo test -p exercises closures`.

/// Exercise 1: a function that accepts any closure (or function) from `i32` to `i32`.
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    todo!("call f on x, then call f on the result")
}

/// Exercise 2: return a closure that captures `n` by value.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    // stub: a closure that panics when called — replace it with the real one
    move |x| todo!("return a closure that adds n to x; it must own n (move)")
}

/// Exercise 3: a closure with private mutable state: 1, 2, 3, ...
pub fn make_counter() -> impl FnMut() -> u32 {
    // stub: a closure that panics when called — replace it with the real one
    || todo!("own a counter variable; each call adds 1 and returns the new value")
}

/// Exercise 4: combine two closures into one (`g` after `f`).
pub fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    // stub: a closure that panics when called — replace it with the real one
    move |x| todo!("apply f to x, then g to the result")
}

/// Exercise 5: build one boxed closure from a list of operation names.
/// Known names: "double", "inc", "square", "negate". Unknown names are skipped.
#[allow(clippy::type_complexity)] // the Vec of boxed closures is the point of the exercise
pub fn pipeline(ops: &[&str]) -> Box<dyn Fn(i32) -> i32> {
    todo!(
        "map each name to a boxed closure, skip unknown names, return one closure applying them in order"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_apply_twice() {
        assert_eq!(apply_twice(|x| x + 3, 1), 7);
        assert_eq!(apply_twice(|x| x * x, 3), 81);
        let offset = 10;
        assert_eq!(apply_twice(|x| x - offset, 0), -20); // captures `offset`
        fn plain(x: i32) -> i32 {
            x + 1
        }
        assert_eq!(apply_twice(plain, 0), 2); // a plain fn works too
    }

    #[test]
    fn ex2_make_adder() {
        let add5 = make_adder(5);
        let add_neg = make_adder(-1);
        assert_eq!(add5(10), 15);
        assert_eq!(add5(0), 5);
        assert_eq!(add_neg(10), 9);
    }

    #[test]
    fn ex3_make_counter() {
        let mut a = make_counter();
        let mut b = make_counter();
        assert_eq!(a(), 1);
        assert_eq!(a(), 2);
        assert_eq!(b(), 1); // independent state
        assert_eq!(a(), 3);
    }

    #[test]
    fn ex4_compose() {
        let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
        assert_eq!(inc_then_double(4), 10);
        let len_then_text = compose(|s: &str| s.len(), |n: usize| format!("{n} chars"));
        assert_eq!(len_then_text("hello"), "5 chars");
    }

    #[test]
    fn ex5_pipeline() {
        let p = pipeline(&["double", "inc", "square"]);
        assert_eq!(p(3), 49); // ((3*2)+1)^2
        let q = pipeline(&["inc", "bogus", "negate"]);
        assert_eq!(q(4), -5);
        let empty = pipeline(&[]);
        assert_eq!(empty(9), 9);
    }
}
