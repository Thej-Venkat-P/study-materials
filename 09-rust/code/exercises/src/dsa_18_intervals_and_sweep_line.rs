//! DSA lesson 18 — Intervals and sweep line (exercises).
//!
//! The lesson is `08-dsa/18_intervals_and_sweep_line.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_18` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures
#![allow(unused_imports)] // the imports are for your solutions

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /// LeetCode 56 — Merge Intervals: sort by start, then extend or append.
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!(
            "sort_unstable_by_key on the start; if the last merged block ends at or after iv[0], raise its end with max, otherwise push iv"
        )
    }

    /// LeetCode 57 — Insert Interval: copy, absorb, copy. The input is already sorted.
    pub fn insert(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {
        todo!(
            "keep (start, end) of the new interval; push intervals that end before start, absorb those that start at or before end, push the block once, then the rest"
        )
    }

    /// LeetCode 253 — Meeting Rooms II: a min-heap of the end times of the rooms in use.
    pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
        todo!(
            "sort by start; BinaryHeap<Reverse<i32>> of end times; if the earliest end is <= the new start, pop it (reuse the room); push the new end; the answer is the heap's size"
        )
    }

    /// LeetCode 1094 — Car Pooling: sweep over +passengers / -passengers events.
    pub fn car_pooling(trips: Vec<Vec<i32>>, capacity: i32) -> bool {
        todo!(
            "events (from, +passengers) and (to, -passengers); sort the tuples (at equal places the negative change comes first); a running sum must never exceed capacity"
        )
    }

    /// LeetCode 218 — The Skyline Problem: sweep the edges with a max-heap of (height, right edge).
    pub fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!(
            "collect and sort all left and right edges; at each x push the buildings that started, pop tops with right <= x (lazy deletion), and record [x, height] when the height changes"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(items: &[[i32; 2]]) -> Vec<Vec<i32>> {
        items.iter().map(|r| r.to_vec()).collect()
    }

    fn rows3(items: &[[i32; 3]]) -> Vec<Vec<i32>> {
        items.iter().map(|r| r.to_vec()).collect()
    }

    #[test]
    fn merge_cases() {
        let got = Solution::merge(rows(&[[8, 10], [1, 3], [2, 6], [15, 18]]));
        assert_eq!(got, rows(&[[1, 6], [8, 10], [15, 18]]));
        assert_eq!(Solution::merge(rows(&[[4, 5], [1, 4]])), rows(&[[1, 5]])); // touching merges
        assert_eq!(Solution::merge(rows(&[[1, 9], [2, 3]])), rows(&[[1, 9]])); // nested
        assert_eq!(Solution::merge(rows(&[[5, 7]])), rows(&[[5, 7]]));
    }

    #[test]
    fn insert_cases() {
        let given = rows(&[[1, 2], [3, 5], [6, 7], [8, 10], [12, 16]]);
        let got = Solution::insert(given, vec![4, 8]);
        assert_eq!(got, rows(&[[1, 2], [3, 10], [12, 16]]));
        assert_eq!(Solution::insert(vec![], vec![5, 7]), rows(&[[5, 7]]));
        let got = Solution::insert(rows(&[[3, 5]]), vec![0, 1]);
        assert_eq!(got, rows(&[[0, 1], [3, 5]]));
        let got = Solution::insert(rows(&[[1, 5]]), vec![6, 8]);
        assert_eq!(got, rows(&[[1, 5], [6, 8]]));
    }

    #[test]
    fn min_meeting_rooms_cases() {
        let day = [[9, 12], [9, 10], [10, 13], [11, 14], [12, 15], [13, 16]];
        assert_eq!(Solution::min_meeting_rooms(rows(&day)), 3);
        assert_eq!(Solution::min_meeting_rooms(rows(&[[7, 10], [2, 4]])), 1);
        assert_eq!(Solution::min_meeting_rooms(rows(&[[1, 5], [5, 8]])), 1); // touching: one room
        assert_eq!(Solution::min_meeting_rooms(vec![]), 0);
    }

    #[test]
    fn car_pooling_cases() {
        assert!(!Solution::car_pooling(rows3(&[[2, 1, 5], [3, 3, 7]]), 4));
        assert!(Solution::car_pooling(rows3(&[[2, 1, 5], [3, 3, 7]]), 5));
        assert!(Solution::car_pooling(rows3(&[[2, 1, 5], [3, 5, 7]]), 3)); // out before in
        assert!(!Solution::car_pooling(rows3(&[[9, 0, 1]]), 4));
    }

    #[test]
    fn get_skyline_cases() {
        let city = rows3(&[
            [1, 5, 4],
            [3, 8, 7],
            [6, 10, 5],
            [12, 15, 6],
            [13, 17, 3],
            [15, 18, 6],
        ]);
        let expected = rows(&[[1, 4], [3, 7], [8, 5], [10, 0], [12, 6], [18, 0]]);
        assert_eq!(Solution::get_skyline(city), expected);
        let nested = rows3(&[[0, 9, 2], [2, 4, 5]]);
        assert_eq!(
            Solution::get_skyline(nested),
            rows(&[[0, 2], [2, 5], [4, 2], [9, 0]])
        );
        assert_eq!(
            Solution::get_skyline(rows3(&[[2, 3, 1]])),
            rows(&[[2, 1], [3, 0]])
        );
    }
}
