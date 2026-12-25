//! DSA lesson 09 — Stacks, queues and monotonic structures (reference solutions).
//!
//! The lesson is `08-dsa/09_stacks_queues_and_monotonic_structures.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_09` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

pub struct Solution;

impl Solution {
    /// LeetCode 20 — Valid Parentheses.
    pub fn is_valid(s: String) -> bool {
        let mut stack = Vec::new();
        for c in s.chars() {
            match c {
                '(' => stack.push(')'), // push the closer we now expect
                '[' => stack.push(']'),
                '{' => stack.push('}'),
                _ => {
                    if stack.pop() != Some(c) {
                        return false; // wrong closer, or nothing to close
                    }
                }
            }
        }
        stack.is_empty()
    }

    /// LeetCode 150 — Evaluate Reverse Polish Notation (Rust's `/` already truncates toward zero).
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();
        for tok in &tokens {
            match tok.as_str() {
                "+" | "-" | "*" | "/" => {
                    let b = stack.pop().unwrap(); // the right operand was pushed last
                    let a = stack.pop().unwrap();
                    stack.push(match tok.as_str() {
                        "+" => a + b,
                        "-" => a - b,
                        "*" => a * b,
                        _ => a / b,
                    });
                }
                number => stack.push(number.parse().unwrap()),
            }
        }
        stack[0]
    }

    /// LeetCode 739 — Daily Temperatures: a monotonic stack of indexes.
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut answer = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new(); // days still waiting; temperatures decrease
        for (i, &t) in temperatures.iter().enumerate() {
            while let Some(&j) = stack.last() {
                if temperatures[j] >= t {
                    break;
                }
                stack.pop();
                answer[j] = (i - j) as i32;
            }
            stack.push(i);
        }
        answer
    }

    /// LeetCode 84 — Largest Rectangle in Histogram: an increasing stack of indexes.
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let mut stack: Vec<usize> = Vec::new();
        let mut best = 0;
        for i in 0..=heights.len() {
            let h = if i < heights.len() { heights[i] } else { 0 }; // a final 0 flushes the stack
            while let Some(&top) = stack.last() {
                if heights[top] < h {
                    break;
                }
                stack.pop();
                let left = stack.last().map_or(0, |&j| j + 1); // just after the previous smaller bar
                best = best.max(heights[top] * (i - left) as i32);
            }
            stack.push(i);
        }
        best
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
        Self::default()
    }

    pub fn push(&mut self, x: i32) {
        self.inbox.push(x);
    }

    /// Pours the inbox into the outbox, but only when the outbox is empty.
    fn refill(&mut self) {
        if self.outbox.is_empty() {
            while let Some(x) = self.inbox.pop() {
                self.outbox.push(x);
            }
        }
    }

    pub fn pop(&mut self) -> i32 {
        self.refill();
        self.outbox.pop().unwrap()
    }

    /// Moving items lazily needs `&mut self`. LeetCode's template declares `&self` on every
    /// method; its own comment says to change that to `&mut self` where you need it.
    pub fn peek(&mut self) -> i32 {
        self.refill();
        *self.outbox.last().unwrap()
    }

    pub fn empty(&self) -> bool {
        self.inbox.is_empty() && self.outbox.is_empty()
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
