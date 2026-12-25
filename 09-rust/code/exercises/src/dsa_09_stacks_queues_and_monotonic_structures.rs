//! DSA lesson 09 — Stacks, queues and monotonic structures (exercises).
//!
//! The lesson is `08-dsa/09_stacks_queues_and_monotonic_structures.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_09` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 20 — Valid Parentheses.
    pub fn is_valid(s: String) -> bool {
        todo!(
            "push the expected closer for every opener; at a closer, stack.pop() must equal Some(c); end empty"
        )
    }

    /// LeetCode 150 — Evaluate Reverse Polish Notation (Rust's `/` already truncates toward zero).
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        todo!("push numbers (parse); at an operator pop b, then a, push a op b")
    }

    /// LeetCode 739 — Daily Temperatures: a monotonic stack of indexes.
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        todo!("stack of indexes; while the top is cooler than today, pop it and record i - j")
    }

    /// LeetCode 84 — Largest Rectangle in Histogram: an increasing stack of indexes.
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        todo!(
            "increasing stack of indexes, loop to len() inclusive with a final height 0; width = i - (new top + 1)"
        )
    }
}

/// LeetCode 232 — Implement Queue using Stacks: amortised O(1) per operation.
#[derive(Default)]
pub struct MyQueue {
    inbox: Vec<i32>,  // new items are pushed here
    outbox: Vec<i32>, // items leave from here, oldest on top
}

impl MyQueue {
    pub fn new() -> Self {
        todo!("Self::default()")
    }

    pub fn push(&mut self, x: i32) {
        todo!("push onto the inbox")
    }

    /// Pours the inbox into the outbox, but only when the outbox is empty.
    fn refill(&mut self) {
        todo!("only when the outbox is empty: pop everything from the inbox onto the outbox")
    }

    pub fn pop(&mut self) -> i32 {
        todo!("refill, then pop the outbox")
    }

    /// Moving items lazily needs `&mut self`. LeetCode's template declares `&self` on every
    /// method; its own comment says to change that to `&mut self` where you need it.
    pub fn peek(&mut self) -> i32 {
        todo!("refill, then read the outbox's last item")
    }

    pub fn empty(&self) -> bool {
        todo!("both stacks empty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_valid_cases() {
        for (s, expected) in [
            ("()", true),
            ("()[]{}", true),
            ("(]", false),
            ("([]{()})", true),
            ("([)]", false),
            ("(((", false),
            ("])", false),
            ("", true),
        ] {
            assert_eq!(Solution::is_valid(s.to_string()), expected, "{s}");
        }
    }

    #[test]
    fn eval_rpn_cases() {
        let eval =
            |tokens: &[&str]| Solution::eval_rpn(tokens.iter().map(|t| t.to_string()).collect());
        assert_eq!(eval(&["2", "1", "+", "3", "*"]), 9);
        assert_eq!(eval(&["4", "13", "5", "/", "+"]), 6);
        assert_eq!(
            eval(&[
                "10", "6", "9", "3", "+", "-11", "*", "/", "*", "17", "+", "5", "+"
            ]),
            22
        );
        assert_eq!(eval(&["7", "-2", "/"]), -3);
        assert_eq!(eval(&["42"]), 42);
    }

    #[test]
    fn daily_temperatures_cases() {
        assert_eq!(
            Solution::daily_temperatures(vec![73, 74, 75, 71, 69, 72, 76, 73]),
            vec![1, 1, 4, 2, 1, 1, 0, 0]
        );
        assert_eq!(
            Solution::daily_temperatures(vec![30, 40, 50, 60]),
            vec![1, 1, 1, 0]
        );
        assert_eq!(
            Solution::daily_temperatures(vec![50, 50, 50]),
            vec![0, 0, 0]
        );
    }

    #[test]
    fn largest_rectangle_area_cases() {
        assert_eq!(Solution::largest_rectangle_area(vec![2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(Solution::largest_rectangle_area(vec![2, 4]), 4);
        assert_eq!(Solution::largest_rectangle_area(vec![1]), 1);
        assert_eq!(Solution::largest_rectangle_area(vec![0]), 0);
        assert_eq!(Solution::largest_rectangle_area(vec![2, 2, 2]), 6);
        assert_eq!(
            Solution::largest_rectangle_area(vec![6, 2, 5, 4, 5, 1, 6]),
            12
        );
    }

    #[test]
    fn my_queue_is_fifo() {
        let mut q = MyQueue::new();
        q.push(1);
        q.push(2);
        assert_eq!(q.peek(), 1);
        assert_eq!(q.pop(), 1);
        assert!(!q.empty());
        q.push(3); // goes to the inbox while 2 is still in the outbox
        assert_eq!(q.pop(), 2);
        assert_eq!(q.pop(), 3);
        assert!(q.empty());
    }
}
