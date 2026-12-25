//! DSA lesson 18 — Intervals and sweep line (reference solutions).
//!
//! The lesson is `08-dsa/18_intervals_and_sweep_line.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_18` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    /// LeetCode 56 — Merge Intervals: sort by start, then extend or append.
    pub fn merge(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        intervals.sort_unstable_by_key(|iv| iv[0]);
        let mut merged: Vec<Vec<i32>> = Vec::new();
        for iv in intervals {
            match merged.last_mut() {
                Some(last) if iv[0] <= last[1] => last[1] = last[1].max(iv[1]), // extend
                _ => merged.push(iv), // a gap: start a new block
            }
        }
        merged
    }

    /// LeetCode 57 — Insert Interval: copy, absorb, copy. The input is already sorted.
    pub fn insert(intervals: Vec<Vec<i32>>, new_interval: Vec<i32>) -> Vec<Vec<i32>> {
        let (mut start, mut end) = (new_interval[0], new_interval[1]);
        let mut out = Vec::with_capacity(intervals.len() + 1);
        let mut rest = intervals.into_iter().peekable();
        while let Some(iv) = rest.next_if(|iv| iv[1] < start) {
            out.push(iv); // completely before the new interval
        }
        while let Some(iv) = rest.next_if(|iv| iv[0] <= end) {
            start = start.min(iv[0]); // overlaps: absorb it
            end = end.max(iv[1]);
        }
        out.push(vec![start, end]);
        out.extend(rest); // completely after
        out
    }

    /// LeetCode 253 — Meeting Rooms II: a min-heap of the end times of the rooms in use.
    pub fn min_meeting_rooms(mut intervals: Vec<Vec<i32>>) -> i32 {
        intervals.sort_unstable_by_key(|iv| iv[0]);
        let mut ends: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
        for iv in &intervals {
            if let Some(&Reverse(earliest)) = ends.peek()
                && earliest <= iv[0]
            {
                ends.pop(); // that room is free again: reuse it
            }
            ends.push(Reverse(iv[1]));
        }
        ends.len() as i32
    }

    /// LeetCode 1094 — Car Pooling: sweep over +passengers / -passengers events.
    pub fn car_pooling(trips: Vec<Vec<i32>>, capacity: i32) -> bool {
        let mut events: Vec<(i32, i32)> = trips
            .iter()
            .flat_map(|t| [(t[1], t[0]), (t[2], -t[0])])
            .collect();
        events.sort_unstable(); // tuples: by place, then the drop-offs (negative) first
        let mut on_board = 0;
        events.iter().all(|&(_, change)| {
            on_board += change;
            on_board <= capacity
        })
    }

    /// LeetCode 218 — The Skyline Problem: sweep the edges with a max-heap of (height, right edge).
    pub fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut xs: Vec<i32> = buildings.iter().flat_map(|b| [b[0], b[1]]).collect();
        xs.sort_unstable();
        xs.dedup();
        let mut heap: BinaryHeap<(i32, i32)> = BinaryHeap::new();
        let mut waiting = buildings.iter().peekable(); // LeetCode sorts them by left edge
        let mut skyline: Vec<Vec<i32>> = Vec::new();
        for x in xs {
            while let Some(b) = waiting.next_if(|b| b[0] <= x) {
                heap.push((b[2], b[1]));
            }
            while heap.peek().is_some_and(|&(_, right)| right <= x) {
                heap.pop(); // this building is already behind us
            }
            let height = heap.peek().map_or(0, |&(h, _)| h);
            if skyline.last().map_or(0, |p| p[1]) != height {
                skyline.push(vec![x, height]);
            }
        }
        skyline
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
