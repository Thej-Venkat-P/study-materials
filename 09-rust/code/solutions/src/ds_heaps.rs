//! DS lesson 08 — Heaps and priority queues (reference solutions).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// LeetCode 703 — Kth Largest Element in a Stream: a min-heap that never holds more than `k` items.
pub struct KthLargest {
    k: usize,
    heap: BinaryHeap<Reverse<i32>>, // the k largest values seen; the smallest of them is on top
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        let mut me = KthLargest {
            k: k as usize,
            heap: BinaryHeap::new(),
        };
        for x in nums {
            me.add(x);
        }
        me
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.heap.push(Reverse(val));
        if self.heap.len() > self.k {
            self.heap.pop(); // drop the smallest: it cannot be the k-th largest any more
        }
        self.heap.peek().unwrap().0
    }
}

/// LeetCode 295 — Find Median from Data Stream: two heaps around the middle.
pub struct MedianFinder {
    low: BinaryHeap<i32>,           // the smaller half, largest on top
    high: BinaryHeap<Reverse<i32>>, // the larger half, smallest on top
}

impl Default for MedianFinder {
    fn default() -> Self {
        Self::new()
    }
}

impl MedianFinder {
    pub fn new() -> Self {
        MedianFinder {
            low: BinaryHeap::new(),
            high: BinaryHeap::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        // Route through `low` then `high` so every item of `low` stays <= every item of `high`.
        self.low.push(num);
        let moved = self.low.pop().unwrap();
        self.high.push(Reverse(moved));
        if self.high.len() > self.low.len() {
            let back = self.high.pop().unwrap().0;
            self.low.push(back);
        }
    }

    pub fn find_median(&self) -> f64 {
        if self.low.len() > self.high.len() {
            *self.low.peek().unwrap() as f64
        } else {
            (*self.low.peek().unwrap() as f64 + self.high.peek().unwrap().0 as f64) / 2.0
        }
    }
}

/// Merge `k` sorted vectors into one sorted vector with a min-heap of the current heads.
pub fn merge_k_sorted(lists: Vec<Vec<i32>>) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (i, list) in lists.iter().enumerate() {
        if let Some(&first) = list.first() {
            heap.push(Reverse((first, i, 0usize))); // (value, which list, position in it)
        }
    }
    let mut out = Vec::with_capacity(lists.iter().map(Vec::len).sum());
    while let Some(Reverse((value, i, pos))) = heap.pop() {
        out.push(value);
        if let Some(&next) = lists[i].get(pos + 1) {
            heap.push(Reverse((next, i, pos + 1)));
        }
    }
    out
}

pub struct Solution;

impl Solution {
    /// LeetCode 1046 — Last Stone Weight.
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
        let mut heap = BinaryHeap::from(stones); // heapify in O(n)
        while heap.len() > 1 {
            let (a, b) = (heap.pop().unwrap(), heap.pop().unwrap());
            if a != b {
                heap.push(a - b); // a >= b, so the difference is positive
            }
        }
        heap.pop().unwrap_or(0)
    }

    /// LeetCode 347 — Top K Frequent Elements (any order).
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for x in nums {
            *counts.entry(x).or_insert(0) += 1;
        }
        let k = k as usize;
        let mut heap: BinaryHeap<Reverse<(usize, i32)>> = BinaryHeap::new(); // min-heap of (count, value)
        for (&value, &count) in &counts {
            heap.push(Reverse((count, value)));
            if heap.len() > k {
                heap.pop(); // evict the least frequent
            }
        }
        heap.into_iter().map(|Reverse((_, value))| value).collect()
    }

    /// LeetCode 743 — Network Delay Time: Dijkstra from `k` (1-based); `-1` if some node is unreachable.
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        let n = n as usize;
        let mut graph: Vec<Vec<(usize, i32)>> = vec![Vec::new(); n];
        for t in &times {
            graph[t[0] as usize - 1].push((t[1] as usize - 1, t[2]));
        }
        let mut dist = vec![i32::MAX; n];
        let mut heap = BinaryHeap::new();
        dist[k as usize - 1] = 0;
        heap.push(Reverse((0, k as usize - 1))); // (distance, node): the tuple orders by distance first
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                continue; // a stale entry: a shorter path to `u` was already processed
            }
            for &(v, w) in &graph[u] {
                if d + w < dist[v] {
                    dist[v] = d + w;
                    heap.push(Reverse((dist[v], v)));
                }
            }
        }
        match dist.iter().max() {
            Some(&m) if m != i32::MAX => m,
            _ => -1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_stone_weight_cases() {
        assert_eq!(Solution::last_stone_weight(vec![2, 7, 4, 1, 8, 1]), 1);
        assert_eq!(Solution::last_stone_weight(vec![1]), 1);
        assert_eq!(Solution::last_stone_weight(vec![3, 3]), 0);
        assert_eq!(Solution::last_stone_weight(vec![]), 0);
    }

    #[test]
    fn kth_largest_stream() {
        let mut k = KthLargest::new(3, vec![4, 5, 8, 2]);
        assert_eq!(k.add(3), 4);
        assert_eq!(k.add(5), 5);
        assert_eq!(k.add(10), 5);
        assert_eq!(k.add(9), 8);
        assert_eq!(k.add(4), 8);
        let mut one = KthLargest::new(1, vec![]);
        assert_eq!(one.add(-3), -3);
        assert_eq!(one.add(-2), -2);
    }

    #[test]
    fn top_k_frequent_cases() {
        let mut got = Solution::top_k_frequent(vec![1, 1, 1, 2, 2, 3], 2);
        got.sort();
        assert_eq!(got, vec![1, 2]);
        assert_eq!(Solution::top_k_frequent(vec![7], 1), vec![7]);
        let mut got = Solution::top_k_frequent(vec![4, 4, 4, 5, 5, 6, 6, 6, 6], 1);
        got.sort();
        assert_eq!(got, vec![6]);
    }

    #[test]
    fn merge_k_sorted_cases() {
        assert_eq!(
            merge_k_sorted(vec![vec![1, 4, 7], vec![2, 5], vec![0, 3, 6, 9]]),
            vec![0, 1, 2, 3, 4, 5, 6, 7, 9]
        );
        assert_eq!(merge_k_sorted(vec![vec![], vec![1], vec![]]), vec![1]);
        assert!(merge_k_sorted(vec![]).is_empty());
        assert_eq!(merge_k_sorted(vec![vec![2, 2], vec![2]]), vec![2, 2, 2]);
    }

    #[test]
    fn median_stream() {
        let mut m = MedianFinder::new();
        m.add_num(1);
        assert_eq!(m.find_median(), 1.0);
        m.add_num(2);
        assert_eq!(m.find_median(), 1.5);
        m.add_num(3);
        assert_eq!(m.find_median(), 2.0);
        m.add_num(-5);
        assert_eq!(m.find_median(), 1.5);
        m.add_num(100);
        assert_eq!(m.find_median(), 2.0);
    }

    #[test]
    fn network_delay_cases() {
        let times = vec![vec![2, 1, 1], vec![2, 3, 1], vec![3, 4, 1]];
        assert_eq!(Solution::network_delay_time(times, 4, 2), 2);
        assert_eq!(Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 1), 1);
        assert_eq!(Solution::network_delay_time(vec![vec![1, 2, 1]], 2, 2), -1);
        // a shorter path found later must win: 1 -> 3 is 10 directly but 2 via node 2
        let times = vec![vec![1, 3, 10], vec![1, 2, 1], vec![2, 3, 1]];
        assert_eq!(Solution::network_delay_time(times, 3, 1), 2);
        assert_eq!(Solution::network_delay_time(vec![], 1, 1), 0);
    }
}
