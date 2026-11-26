//! DS lesson 06 — BTreeMap and BTreeSet as sorted containers (reference solutions).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s and `String`s; we keep its exact signatures

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Bound::{Excluded, Unbounded};

/// The largest item `<= x` and the smallest item `>= x` (Python's `SortedList` floor and ceiling).
pub fn floor_ceiling(set: &BTreeSet<i32>, x: i32) -> (Option<i32>, Option<i32>) {
    let floor = set.range(..=x).next_back().copied();
    let ceiling = set.range(x..).next().copied();
    (floor, ceiling)
}

/// A sorted multiset of `i32`: a `BTreeMap` from value to how many copies there are.
pub struct MultiSet {
    counts: BTreeMap<i32, usize>,
    len: usize,
}

impl Default for MultiSet {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiSet {
    pub fn new() -> Self {
        MultiSet {
            counts: BTreeMap::new(),
            len: 0,
        }
    }

    /// Add one copy of `x`.
    pub fn insert(&mut self, x: i32) {
        *self.counts.entry(x).or_insert(0) += 1;
        self.len += 1;
    }

    /// Remove one copy of `x`; `false` if there was none. A count that reaches 0 removes the key.
    pub fn remove(&mut self, x: i32) -> bool {
        match self.counts.get_mut(&x) {
            None => false,
            Some(c) => {
                *c -= 1;
                if *c == 0 {
                    self.counts.remove(&x);
                }
                self.len -= 1;
                true
            }
        }
    }

    /// How many copies of `x` are stored.
    pub fn count(&self, x: i32) -> usize {
        self.counts.get(&x).copied().unwrap_or(0)
    }

    /// Total number of copies.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The smallest value, if any.
    pub fn min(&self) -> Option<i32> {
        self.counts.first_key_value().map(|(&k, _)| k)
    }

    /// The largest value, if any.
    pub fn max(&self) -> Option<i32> {
        self.counts.last_key_value().map(|(&k, _)| k)
    }
}

/// LeetCode 981 — Time Based Key-Value Store.
pub struct TimeMap {
    data: HashMap<String, BTreeMap<i32, String>>,
}

impl Default for TimeMap {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeMap {
    pub fn new() -> Self {
        TimeMap {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.data.entry(key).or_default().insert(timestamp, value);
    }

    /// The value stored at the largest timestamp `<= timestamp`, or `""`.
    pub fn get(&self, key: String, timestamp: i32) -> String {
        self.data
            .get(&key)
            .and_then(|m| m.range(..=timestamp).next_back())
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }
}

/// LeetCode 729 — My Calendar I: book half-open intervals `[start, end)` that never overlap.
pub struct MyCalendar {
    booked: BTreeMap<i32, i32>, // start -> end, all disjoint
}

impl Default for MyCalendar {
    fn default() -> Self {
        Self::new()
    }
}

impl MyCalendar {
    pub fn new() -> Self {
        MyCalendar {
            booked: BTreeMap::new(),
        }
    }

    pub fn book(&mut self, start: i32, end: i32) -> bool {
        // The only booking that can collide on the left is the one with the largest start < end;
        // later starts are >= end. The intervals are disjoint, so checking its end is enough.
        if let Some((_, &prev_end)) = self.booked.range(..end).next_back()
            && prev_end > start
        {
            return false;
        }
        self.booked.insert(start, end);
        true
    }
}

/// LeetCode 352 — Data Stream as Disjoint Intervals.
pub struct SummaryRanges {
    intervals: BTreeMap<i32, i32>, // start -> end (inclusive), disjoint and not touching
}

impl Default for SummaryRanges {
    fn default() -> Self {
        Self::new()
    }
}

impl SummaryRanges {
    pub fn new() -> Self {
        SummaryRanges {
            intervals: BTreeMap::new(),
        }
    }

    pub fn add_num(&mut self, value: i32) {
        let (mut start, mut end) = (value, value);
        if let Some((&s, &e)) = self.intervals.range(..=value).next_back() {
            if e >= value {
                return; // already covered
            }
            if e + 1 == value {
                start = s; // extend the interval on the left
            }
        }
        // (LeetCode keeps values in 0..=10_000, so `value + 1` cannot overflow.)
        if let Some((&s, &e)) = self.intervals.range((Excluded(value), Unbounded)).next()
            && s == value + 1
        {
            end = e; // swallow the interval on the right
            self.intervals.remove(&s);
        }
        self.intervals.insert(start, end);
    }

    pub fn get_intervals(&self) -> Vec<Vec<i32>> {
        self.intervals.iter().map(|(&s, &e)| vec![s, e]).collect()
    }
}

impl SummaryRanges {
    /// Not part of LeetCode: how many separate intervals there are.
    pub fn interval_count(&self) -> usize {
        self.intervals.len()
    }
}

pub struct Solution;

impl Solution {
    /// LeetCode 220 — Contains Duplicate III: two indices at most `index_diff` apart whose values
    /// differ by at most `value_diff`. A `BTreeSet` holds the sliding window of the last `index_diff` values.
    pub fn contains_nearby_almost_duplicate(
        nums: Vec<i32>,
        index_diff: i32,
        value_diff: i32,
    ) -> bool {
        let (k, t) = (index_diff as usize, value_diff as i64);
        let mut window: BTreeSet<i64> = BTreeSet::new();
        for (i, &x) in nums.iter().enumerate() {
            let x = x as i64;
            // Any window value in [x - t, x + t] is a hit; the smallest one >= x - t is enough to test.
            if let Some(&near) = window.range(x - t..).next()
                && near <= x + t
            {
                return true;
            }
            window.insert(x);
            if i >= k {
                window.remove(&(nums[i - k] as i64));
            }
        }
        false
    }

    /// LeetCode 1438 — Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit.
    pub fn longest_subarray(nums: Vec<i32>, limit: i32) -> i32 {
        let mut window: BTreeMap<i32, usize> = BTreeMap::new(); // a multiset of the current window
        let (mut left, mut best) = (0, 0);
        for right in 0..nums.len() {
            *window.entry(nums[right]).or_insert(0) += 1;
            loop {
                let lo = *window.first_key_value().unwrap().0;
                let hi = *window.last_key_value().unwrap().0;
                if (hi as i64 - lo as i64) <= limit as i64 {
                    break;
                }
                let c = window.get_mut(&nums[left]).unwrap();
                *c -= 1;
                if *c == 0 {
                    window.remove(&nums[left]);
                }
                left += 1;
            }
            best = best.max(right + 1 - left);
        }
        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_and_ceiling() {
        let s: BTreeSet<i32> = [10, 20, 30, 40].into_iter().collect();
        assert_eq!(floor_ceiling(&s, 25), (Some(20), Some(30)));
        assert_eq!(floor_ceiling(&s, 20), (Some(20), Some(20)));
        assert_eq!(floor_ceiling(&s, 5), (None, Some(10)));
        assert_eq!(floor_ceiling(&s, 99), (Some(40), None));
        assert_eq!(floor_ceiling(&BTreeSet::new(), 1), (None, None));
    }

    #[test]
    fn multiset_behaves() {
        let mut m = MultiSet::new();
        assert!(m.is_empty());
        assert_eq!((m.min(), m.max()), (None, None));
        for x in [5, 1, 5, 9, 1, 5] {
            m.insert(x);
        }
        assert_eq!((m.len(), m.count(5), m.count(1), m.count(7)), (6, 3, 2, 0));
        assert_eq!((m.min(), m.max()), (Some(1), Some(9)));
        assert!(m.remove(1) && m.remove(1));
        assert!(!m.remove(1), "no copies of 1 are left");
        assert_eq!(m.min(), Some(5));
        assert!(m.remove(9));
        assert_eq!(m.max(), Some(5));
        assert_eq!(m.len(), 3);
    }

    #[test]
    fn time_map_cases() {
        let mut t = TimeMap::new();
        t.set("foo".into(), "bar".into(), 1);
        assert_eq!(t.get("foo".into(), 1), "bar");
        assert_eq!(t.get("foo".into(), 3), "bar");
        t.set("foo".into(), "bar2".into(), 4);
        assert_eq!(t.get("foo".into(), 4), "bar2");
        assert_eq!(t.get("foo".into(), 5), "bar2");
        assert_eq!(t.get("foo".into(), 0), "");
        assert_eq!(t.get("missing".into(), 9), "");
    }

    #[test]
    fn calendar_cases() {
        let mut c = MyCalendar::new();
        assert!(c.book(10, 20));
        assert!(!c.book(15, 25));
        assert!(
            c.book(20, 30),
            "touching at 20 is fine: intervals are half-open"
        );
        assert!(!c.book(5, 11));
        assert!(c.book(0, 10));
        assert!(!c.book(0, 30));
        assert!(!c.book(12, 13));
    }

    #[test]
    fn nearby_almost_duplicate_cases() {
        assert!(Solution::contains_nearby_almost_duplicate(
            vec![1, 2, 3, 1],
            3,
            0
        ));
        assert!(Solution::contains_nearby_almost_duplicate(
            vec![1, 0, 1, 1],
            1,
            2
        ));
        assert!(!Solution::contains_nearby_almost_duplicate(
            vec![1, 5, 9, 1, 5, 9],
            2,
            3
        ));
        assert!(!Solution::contains_nearby_almost_duplicate(vec![], 1, 1));
        // the difference would overflow an i32
        assert!(!Solution::contains_nearby_almost_duplicate(
            vec![i32::MIN, i32::MAX],
            1,
            i32::MAX
        ));
        assert!(Solution::contains_nearby_almost_duplicate(
            vec![-1, i32::MAX - 1, i32::MAX],
            2,
            1
        ));
    }

    #[test]
    fn summary_ranges_example() {
        let mut s = SummaryRanges::new();
        assert!(s.get_intervals().is_empty());
        let mut seen = Vec::new();
        for v in [1, 3, 7, 2, 6] {
            s.add_num(v);
            seen.push(s.get_intervals());
        }
        assert_eq!(seen[0], vec![vec![1, 1]]);
        assert_eq!(seen[1], vec![vec![1, 1], vec![3, 3]]);
        assert_eq!(seen[2], vec![vec![1, 1], vec![3, 3], vec![7, 7]]);
        assert_eq!(seen[3], vec![vec![1, 3], vec![7, 7]]);
        assert_eq!(seen[4], vec![vec![1, 3], vec![6, 7]]);
        s.add_num(2); // duplicate
        s.add_num(4);
        s.add_num(5);
        assert_eq!(s.get_intervals(), vec![vec![1, 7]]);
        assert_eq!(s.interval_count(), 1);
    }

    #[test]
    fn longest_subarray_cases() {
        assert_eq!(Solution::longest_subarray(vec![8, 2, 4, 7], 4), 2);
        assert_eq!(Solution::longest_subarray(vec![10, 1, 2, 4, 7, 2], 5), 4);
        assert_eq!(
            Solution::longest_subarray(vec![4, 2, 2, 2, 4, 4, 2, 2], 0),
            3
        );
    }
}
