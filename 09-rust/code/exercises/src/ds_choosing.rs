//! DS lesson 13 — Choosing the right structure (exercises).

// Hints: top-k wants `std::cmp::Reverse` and `std::collections::BinaryHeap`; the calendar's
// floor/ceiling queries want `std::ops::Bound::{Excluded, Unbounded}` (or `range(..=x)` and `range(x + 1..)`).
use std::collections::{BTreeMap, HashMap};

/// LeetCode 729 — My Calendar I: reject a booking that overlaps an existing one.
/// The judge's Rust template spells `book(&self, ..)`; `&mut self` is accepted there too.
#[derive(Default)]
pub struct MyCalendar {
    booked: BTreeMap<i32, i32>, // start -> end, half-open [start, end)
}

impl MyCalendar {
    pub fn new() -> Self {
        MyCalendar::default()
    }

    pub fn book(&mut self, start_time: i32, end_time: i32) -> bool {
        todo!("floor and ceiling in a BTreeMap")
    }
}

/// LeetCode 981 — Time Based Key-Value Store: per key, a list of (timestamp, value) in increasing time.
#[derive(Default)]
pub struct TimeMap {
    data: HashMap<String, Vec<(i32, String)>>,
}

impl TimeMap {
    pub fn new() -> Self {
        TimeMap::default()
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        todo!("push onto the key's history")
    }

    pub fn get(&self, key: String, timestamp: i32) -> String {
        todo!("partition_point on the timestamps")
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 128 — Longest Consecutive Sequence: a `HashSet`, counting only from sequence starts.
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        todo!("a HashSet; count only from run starts")
    }

    /// LeetCode 347 — Top K Frequent Elements: count with a `HashMap`, keep the k best in a min-heap.
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        todo!("count, then a size-k min-heap")
    }

    /// LeetCode 739 — Daily Temperatures: a monotonic stack of days still waiting for a warmer one.
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        todo!("monotonic stack of indices")
    }

    /// LeetCode 49 — Group Anagrams: the key is the 26 letter counts (a `[u8; 26]` is hashable).
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        todo!("a [u8; 26] count array as the key")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn longest_consecutive_cases() {
        assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
        assert_eq!(
            Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
            9
        );
        assert_eq!(Solution::longest_consecutive(vec![]), 0);
        assert_eq!(Solution::longest_consecutive(vec![5, 5, 5]), 1);
        assert_eq!(Solution::longest_consecutive(vec![-2, -1, 0, 1]), 4);
    }

    #[test]
    fn top_k_frequent_cases() {
        let mut got = Solution::top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2);
        got.sort();
        assert_eq!(got, vec![1, 2]);
        assert_eq!(Solution::top_k_frequent(vec![1], 1), vec![1]);
        let mut all = Solution::top_k_frequent(vec![4, 4, 5, 6, 6, 6], 3);
        all.sort();
        assert_eq!(all, vec![4, 5, 6]);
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
        assert_eq!(Solution::daily_temperatures(vec![30, 30]), vec![0, 0]);
        assert_eq!(Solution::daily_temperatures(vec![]), Vec::<i32>::new());
    }

    #[test]
    fn my_calendar_cases() {
        let mut cal = MyCalendar::new();
        assert!(cal.book(10, 20));
        assert!(!cal.book(15, 25)); // overlaps the end of [10, 20)
        assert!(cal.book(20, 30)); // touching is allowed: the interval is half-open
        assert!(!cal.book(5, 11)); // overlaps the start
        assert!(cal.book(0, 10));
        assert!(!cal.book(12, 14)); // inside an existing booking
        assert!(!cal.book(0, 100)); // swallows several bookings
    }

    #[test]
    fn time_map_cases() {
        let mut tm = TimeMap::new();
        tm.set("love".into(), "high".into(), 10);
        tm.set("love".into(), "low".into(), 20);
        assert_eq!(tm.get("love".into(), 5), "");
        assert_eq!(tm.get("love".into(), 10), "high");
        assert_eq!(tm.get("love".into(), 15), "high");
        assert_eq!(tm.get("love".into(), 20), "low");
        assert_eq!(tm.get("love".into(), 99), "low");
        assert_eq!(tm.get("hate".into(), 10), "");
    }

    #[test]
    fn group_anagrams_cases() {
        let mut got =
            Solution::group_anagrams(strings(&["eat", "tea", "tan", "ate", "nat", "bat"]));
        for g in got.iter_mut() {
            g.sort();
        }
        got.sort();
        let want = vec![
            strings(&["ate", "eat", "tea"]),
            strings(&["bat"]),
            strings(&["nat", "tan"]),
        ];
        assert_eq!(got, want);
        assert_eq!(
            Solution::group_anagrams(strings(&[""])),
            vec![strings(&[""])]
        );
        assert_eq!(Solution::group_anagrams(vec![]), Vec::<Vec<String>>::new());
    }
}
