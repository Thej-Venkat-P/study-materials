//! DSA lesson 25 — Design a data structure (reference solutions).
//!
//! The lesson is `08-dsa/25_design_a_data_structure.ipynb`; its "In Rust" section explains them.
//! Run the tests with `cargo test -p solutions dsa_25` (from `09-rust/code`).

use std::collections::HashMap;

/// One cache entry, or the sentinel of a list. `prev` and `next` are positions in `LFUCache::nodes`.
struct Node {
    key: i32,
    value: i32,
    uses: usize,
    prev: usize,
    next: usize,
}

/// LeetCode 460 — LFU Cache: a hash map plus one doubly linked list per number of uses, all O(1).
pub struct LFUCache {
    capacity: usize,
    place: HashMap<i32, usize>, // key → position in `nodes`
    nodes: Vec<Node>,           // the arena: every node of every list
    lists: Vec<usize>,          // lists[u] = sentinel of the list of keys used u times
    fewest: usize,              // smallest number of uses of any key
}

impl LFUCache {
    pub fn new(capacity: i32) -> Self {
        LFUCache {
            capacity: capacity as usize,
            place: HashMap::new(),
            nodes: Vec::new(),
            lists: Vec::new(),
            fewest: 0,
        }
    }

    /// The sentinel for `uses`; creates the missing lists. An empty list points to itself.
    fn sentinel(&mut self, uses: usize) -> usize {
        while self.lists.len() <= uses {
            let at = self.nodes.len();
            self.nodes.push(Node {
                key: 0,
                value: 0,
                uses: 0,
                prev: at,
                next: at,
            });
            self.lists.push(at);
        }
        self.lists[uses]
    }

    /// Takes node `i` out of its list.
    fn unlink(&mut self, i: usize) {
        let (prev, next) = (self.nodes[i].prev, self.nodes[i].next);
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
    }

    /// Puts node `i` at the newest end of the list for its number of uses.
    fn push_newest(&mut self, i: usize) {
        let s = self.sentinel(self.nodes[i].uses);
        let last = self.nodes[s].prev;
        self.nodes[i].prev = last;
        self.nodes[i].next = s;
        self.nodes[last].next = i;
        self.nodes[s].prev = i;
    }

    /// One more use: the node moves to the next list.
    fn touch(&mut self, i: usize) {
        self.unlink(i);
        let s = self.lists[self.nodes[i].uses];
        if self.nodes[s].next == s && self.fewest == self.nodes[i].uses {
            self.fewest += 1; // its list is empty now, and the node itself is in the next one
        }
        self.nodes[i].uses += 1;
        self.push_newest(i);
    }

    pub fn get(&mut self, key: i32) -> i32 {
        let Some(&i) = self.place.get(&key) else {
            return -1;
        };
        self.touch(i);
        self.nodes[i].value
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.capacity == 0 {
            return;
        }
        if let Some(&i) = self.place.get(&key) {
            self.nodes[i].value = value;
            self.touch(i);
            return;
        }
        let i = if self.place.len() == self.capacity {
            let s = self.lists[self.fewest];
            let victim = self.nodes[s].next; // oldest of the least used
            self.unlink(victim);
            self.place.remove(&self.nodes[victim].key);
            victim // reuse its place in the arena
        } else {
            self.nodes.push(Node {
                key,
                value,
                uses: 1,
                prev: 0,
                next: 0,
            });
            self.nodes.len() - 1
        };
        self.nodes[i].key = key;
        self.nodes[i].value = value;
        self.nodes[i].uses = 1;
        self.place.insert(key, i);
        self.push_newest(i);
        self.fewest = 1;
    }
}

/// LeetCode 895 — Maximum Frequency Stack: one stack per frequency.
#[derive(Default)]
pub struct FreqStack {
    count: HashMap<i32, usize>,
    stacks: Vec<Vec<i32>>, // stacks[f] = values in the order in which they got copy number f + 1
}

impl FreqStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, val: i32) {
        let count = self.count.entry(val).or_insert(0);
        if *count == self.stacks.len() {
            self.stacks.push(Vec::new());
        }
        self.stacks[*count].push(val);
        *count += 1;
    }

    /// Removes the most frequent value; among equals the one pushed last. Needs a non-empty stack.
    pub fn pop(&mut self) -> i32 {
        let top = self.stacks.last_mut().expect("pop on an empty FreqStack");
        let val = top.pop().expect("no stack in the list is empty");
        if top.is_empty() {
            self.stacks.pop();
        }
        if let Some(count) = self.count.get_mut(&val) {
            *count -= 1;
        }
        val
    }
}

/// LeetCode 1146 — Snapshot Array: each element keeps its own short history.
pub struct SnapshotArray {
    history: Vec<Vec<(i32, i32)>>, // history[i] = (snapshot number, value), sorted by number
    snaps: i32,
}

impl SnapshotArray {
    pub fn new(length: i32) -> Self {
        SnapshotArray {
            history: vec![vec![(0, 0)]; length as usize],
            snaps: 0,
        }
    }

    pub fn set(&mut self, index: i32, val: i32) {
        let versions = &mut self.history[index as usize];
        match versions.last_mut() {
            Some(last) if last.0 == self.snaps => last.1 = val, // same snapshot: overwrite
            _ => versions.push((self.snaps, val)),
        }
    }

    pub fn snap(&mut self) -> i32 {
        self.snaps += 1;
        self.snaps - 1
    }

    pub fn get(&self, index: i32, snap_id: i32) -> i32 {
        let versions = &self.history[index as usize];
        // Number of versions with number <= snap_id; at least one, because of (0, 0).
        let after = versions.partition_point(|&(snap, _)| snap <= snap_id);
        versions[after - 1].1
    }
}

const WINDOW: i32 = 300;

/// LeetCode 362 — Design Hit Counter: a ring of 300 counters, one per second.
pub struct HitCounter {
    ring: Vec<(i32, i32)>, // ring[t % 300] = (second t, hits in that second)
}

impl Default for HitCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl HitCounter {
    pub fn new() -> Self {
        HitCounter {
            ring: vec![(-WINDOW, 0); WINDOW as usize],
        }
    }

    pub fn hit(&mut self, timestamp: i32) {
        let slot = &mut self.ring[(timestamp % WINDOW) as usize];
        if slot.0 != timestamp {
            *slot = (timestamp, 0); // the slot belongs to an older second: start again
        }
        slot.1 += 1;
    }

    /// Hits in the 300 seconds that end with `timestamp`.
    pub fn get_hits(&self, timestamp: i32) -> i32 {
        self.ring
            .iter()
            .filter(|(second, _)| timestamp - second < WINDOW)
            .map(|(_, hits)| hits)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny random number generator, so that the test needs no crate.
    fn next(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    #[test]
    fn lfu_leetcode_example() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        cache.put(3, 3); // 2 was used less often
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(3), 3);
        cache.put(4, 4); // 1 and 3 were used twice each; 1 is older
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }

    #[test]
    fn lfu_edge_cases() {
        let mut nothing = LFUCache::new(0);
        nothing.put(1, 1);
        assert_eq!(nothing.get(1), -1);
        let mut one = LFUCache::new(1);
        one.put(1, 1);
        one.put(1, 5); // overwriting counts as a use and evicts nothing
        assert_eq!(one.get(1), 5);
        one.put(2, 2);
        assert_eq!((one.get(1), one.get(2)), (-1, 2));
    }

    #[test]
    fn lfu_against_a_slow_version() {
        let mut seed = 42;
        for capacity in 1..6 {
            let mut cache = LFUCache::new(capacity);
            let mut slow: Vec<(u32, usize, i32, i32)> = Vec::new(); // (uses, last use, key, value)
            for time in 0..3_000 {
                let key = (next(&mut seed) % 9) as i32;
                let found = slow.iter().position(|e| e.2 == key);
                if next(&mut seed).is_multiple_of(2) {
                    let expected = found.map_or(-1, |i| slow[i].3);
                    assert_eq!(cache.get(key), expected);
                    if let Some(i) = found {
                        slow[i].0 += 1;
                        slow[i].1 = time;
                    }
                } else {
                    let value = time as i32;
                    cache.put(key, value);
                    if let Some(i) = found {
                        slow[i] = (slow[i].0 + 1, time, key, value);
                    } else {
                        if slow.len() == capacity as usize {
                            slow.sort_unstable();
                            slow.remove(0);
                        }
                        slow.push((1, time, key, value));
                    }
                }
            }
        }
    }

    #[test]
    fn freq_stack_cases() {
        let mut stack = FreqStack::new();
        for val in [5, 7, 5, 7, 4, 5] {
            stack.push(val);
        }
        let popped: Vec<i32> = (0..6).map(|_| stack.pop()).collect();
        assert_eq!(popped, [5, 7, 5, 4, 7, 5]);
        stack.push(9); // usable again after it was empty
        assert_eq!(stack.pop(), 9);
    }

    #[test]
    fn snapshot_array_cases() {
        let mut array = SnapshotArray::new(3);
        array.set(0, 5);
        assert_eq!(array.snap(), 0);
        array.set(0, 6);
        array.set(0, 7); // same snapshot: only the last value counts
        assert_eq!(array.get(0, 0), 5);
        assert_eq!(array.snap(), 1);
        assert_eq!(array.snap(), 2);
        assert_eq!((array.get(0, 1), array.get(0, 2)), (7, 7));
        assert_eq!(array.get(2, 2), 0); // never set
    }

    #[test]
    fn hit_counter_cases() {
        let mut counter = HitCounter::new();
        for t in [1, 2, 3] {
            counter.hit(t);
        }
        assert_eq!(counter.get_hits(4), 3);
        counter.hit(300);
        assert_eq!(counter.get_hits(300), 4);
        assert_eq!(counter.get_hits(301), 3); // the hit of second 1 is out
        counter.hit(301); // the same slot as second 1
        assert_eq!(counter.get_hits(302), 3);
        assert_eq!(counter.get_hits(5_000), 0);
    }
}
