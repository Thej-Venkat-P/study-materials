//! DS lesson 07 — Stacks, queues and deques (reference solutions).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s and `String`s; we keep its exact signatures

use std::collections::VecDeque;

/// LeetCode 155 — Min Stack: push, pop, top and the minimum, all in O(1).
pub struct MinStack {
    items: Vec<(i32, i32)>, // (value, smallest value in the stack up to and including it)
}

impl Default for MinStack {
    fn default() -> Self {
        Self::new()
    }
}

impl MinStack {
    pub fn new() -> Self {
        MinStack { items: Vec::new() }
    }

    pub fn push(&mut self, val: i32) {
        let min = self.items.last().map_or(val, |&(_, m)| m.min(val));
        self.items.push((val, min));
    }

    pub fn pop(&mut self) {
        self.items.pop();
    }

    pub fn top(&self) -> i32 {
        self.items.last().unwrap().0
    }

    pub fn get_min(&self) -> i32 {
        self.items.last().unwrap().1
    }
}

/// LeetCode 232 — Implement Queue using Stacks.
pub struct MyQueue {
    input: Vec<i32>,  // new items are pushed here
    output: Vec<i32>, // items are popped from here, oldest on top
}

impl Default for MyQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl MyQueue {
    pub fn new() -> Self {
        MyQueue {
            input: Vec::new(),
            output: Vec::new(),
        }
    }

    pub fn push(&mut self, x: i32) {
        self.input.push(x);
    }

    pub fn pop(&mut self) -> i32 {
        self.peek();
        self.output.pop().unwrap()
    }

    pub fn peek(&mut self) -> i32 {
        if self.output.is_empty() {
            // Moving everything reverses the order, so the oldest item ends up on top.
            while let Some(x) = self.input.pop() {
                self.output.push(x);
            }
        }
        *self.output.last().unwrap()
    }

    pub fn empty(&self) -> bool {
        self.input.is_empty() && self.output.is_empty()
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 20 — Valid Parentheses.
    pub fn is_valid(s: String) -> bool {
        let mut stack: Vec<u8> = Vec::new();
        for b in s.bytes() {
            match b {
                b'(' => stack.push(b')'),
                b'[' => stack.push(b']'),
                b'{' => stack.push(b'}'),
                _ => {
                    if stack.pop() != Some(b) {
                        return false;
                    }
                }
            }
        }
        stack.is_empty()
    }

    /// LeetCode 739 — Daily Temperatures: days until a warmer one (0 if never).
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut answer = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new(); // indices whose temperatures decrease from bottom to top
        for (i, &t) in temperatures.iter().enumerate() {
            while let Some(&j) = stack.last()
                && temperatures[j] < t
            {
                answer[j] = (i - j) as i32;
                stack.pop();
            }
            stack.push(i);
        }
        answer
    }

    /// LeetCode 239 — Sliding Window Maximum, with a monotonic deque of indices.
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let mut deque: VecDeque<usize> = VecDeque::new(); // values decrease from front to back
        let mut out = Vec::new();
        for i in 0..nums.len() {
            while deque.back().is_some_and(|&j| nums[j] <= nums[i]) {
                deque.pop_back(); // can never be a maximum again
            }
            deque.push_back(i);
            if deque.front().is_some_and(|&j| j + k <= i) {
                deque.pop_front(); // slid out of the window
            }
            if i + 1 >= k {
                out.push(nums[*deque.front().unwrap()]);
            }
        }
        out
    }

    /// LeetCode 84 — Largest Rectangle in Histogram.
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let n = heights.len();
        let mut stack: Vec<usize> = Vec::new(); // indices with increasing heights
        let mut best = 0;
        for i in 0..=n {
            let h = if i == n { 0 } else { heights[i] }; // a final height 0 flushes the stack
            while let Some(&top) = stack.last()
                && heights[top] >= h
            {
                stack.pop();
                let left = stack.last().map_or(0, |&l| l + 1); // first index of the bar's span
                best = best.max(heights[top] * (i - left) as i32);
            }
            stack.push(i);
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_parentheses() {
        for (s, ok) in [
            ("()", true),
            ("()[]{}", true),
            ("(]", false),
            ("([)]", false),
            ("{[]}", true),
            ("", true),
            ("(", false),
            ("))", false),
        ] {
            assert_eq!(Solution::is_valid(s.to_string()), ok, "{s:?}");
        }
    }

    #[test]
    fn min_stack_example() {
        let mut m = MinStack::new();
        m.push(-2);
        m.push(0);
        m.push(-3);
        assert_eq!(m.get_min(), -3);
        m.pop();
        assert_eq!(m.top(), 0);
        assert_eq!(m.get_min(), -2);
        m.pop();
        m.pop();
        m.push(7);
        assert_eq!((m.top(), m.get_min()), (7, 7));
    }

    #[test]
    fn queue_from_two_stacks() {
        let mut q = MyQueue::new();
        assert!(q.empty());
        q.push(1);
        q.push(2);
        assert_eq!(q.peek(), 1);
        q.push(3);
        assert_eq!(q.pop(), 1);
        assert_eq!(q.pop(), 2);
        q.push(4);
        assert_eq!(q.pop(), 3);
        assert_eq!(q.pop(), 4);
        assert!(q.empty());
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
            Solution::daily_temperatures(vec![30, 30, 30]),
            vec![0, 0, 0]
        );
        assert!(Solution::daily_temperatures(vec![]).is_empty());
    }

    #[test]
    fn sliding_window_maximum() {
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(Solution::max_sliding_window(vec![1], 1), vec![1]);
        assert_eq!(
            Solution::max_sliding_window(vec![9, 8, 7], 1),
            vec![9, 8, 7]
        );
        assert_eq!(
            Solution::max_sliding_window(vec![4, 4, 4, 4], 2),
            vec![4, 4, 4]
        );
        assert_eq!(Solution::max_sliding_window(vec![1, -1], 2), vec![1]);
    }

    #[test]
    fn largest_rectangle() {
        assert_eq!(Solution::largest_rectangle_area(vec![2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(Solution::largest_rectangle_area(vec![2, 4]), 4);
        assert_eq!(Solution::largest_rectangle_area(vec![5]), 5);
        assert_eq!(Solution::largest_rectangle_area(vec![0, 0]), 0);
        assert_eq!(Solution::largest_rectangle_area(vec![3, 3, 3, 3]), 12);
        assert_eq!(Solution::largest_rectangle_area(vec![]), 0);
    }
}
