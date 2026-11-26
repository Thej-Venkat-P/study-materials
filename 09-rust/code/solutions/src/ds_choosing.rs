//! DS lesson 13 — Choosing the right structure (reference solutions).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};
use std::ops::Bound::{Excluded, Unbounded};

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
        // the booking that starts last at or before `start_time` must end by then ...
        let before = self.booked.range(..=start_time).next_back();
        if before.is_some_and(|(_, &end)| end > start_time) {
            return false;
        }
        // ... and the next booking after `start_time` must start no earlier than `end_time`
        let after = self.booked.range((Excluded(start_time), Unbounded)).next();
        if after.is_some_and(|(&next_start, _)| next_start < end_time) {
            return false;
        }
        self.booked.insert(start_time, end_time);
        true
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
        self.data.entry(key).or_default().push((timestamp, value)); // timestamps only increase
    }

    pub fn get(&self, key: String, timestamp: i32) -> String {
        let Some(history) = self.data.get(&key) else {
            return String::new();
        };
        // the first entry with a LATER timestamp; the one before it is the latest at or before `timestamp`
        let idx = history.partition_point(|(t, _)| *t <= timestamp);
        if idx == 0 {
            String::new()
        } else {
            history[idx - 1].1.clone()
        }
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 128 — Longest Consecutive Sequence: a `HashSet`, counting only from sequence starts.
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let set: HashSet<i32> = nums.into_iter().collect();
        let mut best = 0;
        for &x in &set {
            if set.contains(&(x - 1)) {
                continue; // not the start of a run
            }
            let mut len = 1;
            while set.contains(&(x + len)) {
                len += 1;
            }
            best = best.max(len);
        }
        best
    }

    /// LeetCode 347 — Top K Frequent Elements: count with a `HashMap`, keep the k best in a min-heap.
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for x in nums {
            *counts.entry(x).or_insert(0) += 1;
        }
        let mut heap = BinaryHeap::new(); // holds at most k (count, value) pairs, the smallest on top
        for (value, count) in counts {
            heap.push(Reverse((count, value)));
            if heap.len() > k as usize {
                heap.pop();
            }
        }
        heap.into_iter().map(|Reverse((_, value))| value).collect()
    }

    /// LeetCode 739 — Daily Temperatures: a monotonic stack of days still waiting for a warmer one.
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut answer = vec![0; temperatures.len()];
        let mut waiting: Vec<usize> = Vec::new(); // indices, temperatures decreasing from bottom to top
        for (day, &temp) in temperatures.iter().enumerate() {
            while let Some(&top) = waiting.last() {
                if temperatures[top] >= temp {
                    break;
                }
                waiting.pop();
                answer[top] = (day - top) as i32;
            }
            waiting.push(day);
        }
        answer
    }

    /// LeetCode 49 — Group Anagrams: the key is the 26 letter counts (a `[u8; 26]` is hashable).
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<[u8; 26], Vec<String>> = HashMap::new();
        for s in strs {
            let mut key = [0u8; 26];
            for b in s.bytes() {
                key[(b - b'a') as usize] += 1;
            }
            groups.entry(key).or_default().push(s);
        }
        groups.into_values().collect()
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
