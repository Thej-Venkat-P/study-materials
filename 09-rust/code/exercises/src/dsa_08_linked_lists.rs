//! DSA lesson 08 — Linked lists (exercises).
//!
//! The lesson is `08-dsa/08_linked_lists.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! Run the tests with `cargo test -p exercises dsa_08` (from `09-rust/code`).

use std::collections::HashMap;

pub struct Solution;

/// LeetCode's singly linked list node (its exact shape; `new` is `pub` here so other modules can use it).
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

/// Builds a list from a slice (a test helper, not part of LeetCode's API).
pub fn from_vec(values: &[i32]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &val in values.iter().rev() {
        head = Some(Box::new(ListNode { val, next: head }));
    }
    head
}

/// Reads a list back into a `Vec` (a test helper).
pub fn to_vec(mut list: &Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    while let Some(node) = list {
        out.push(node.val);
        list = &node.next;
    }
    out
}

impl Solution {
    /// LeetCode 206 — Reverse Linked List: `take()` detaches the rest before the arrow is turned.
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!(
            "while let Some(mut node) = curr {{ curr = node.next.take(); node.next = prev; prev = Some(node); }}"
        )
    }

    /// LeetCode 876 — Middle of the Linked List (the second middle for even lengths).
    pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!(
            "slow = &head, fast = &head (shared borrows); step fast twice and slow once; clone slow at the end"
        )
    }

    /// LeetCode 21 — Merge Two Sorted Lists, relinking nodes onto a dummy tail.
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        todo!(
            "dummy Box + `tail = tail.next.insert(node)`; take() the smaller front node and advance its list"
        )
    }

    /// LeetCode 19 — Remove Nth Node From End of List: count, then walk with one `&mut` cursor.
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        todo!(
            "count the length, then walk len - n steps from a dummy with one &mut cursor; unlink with take()"
        )
    }

    /// LeetCode 287 — Find the Duplicate Number: Floyd's cycle detection on `i -> nums[i]`.
    pub fn find_duplicate(nums: Vec<i32>) -> i32 {
        todo!(
            "Floyd on indexes with next(i) = nums[i]: find a meeting point, then restart one pointer at nums[0]"
        )
    }
}

const HEAD: usize = 0; // index of the head sentinel in the arena
const TAIL: usize = 1; // index of the tail sentinel

/// One node of the LRU list; `prev` and `next` are indexes into `LRUCache::nodes`.
struct LruNode {
    key: i32,
    val: i32,
    prev: usize,
    next: usize,
}

/// LeetCode 146 — LRU Cache: a hash map into a doubly linked list kept in a `Vec` arena.
///
/// `head.next` is the most recently used node, `tail.prev` the least recently used.
/// The private helpers `unlink` and `push_front` are provided in the exercise version too.
#[allow(clippy::upper_case_acronyms)] // LeetCode's name
pub struct LRUCache {
    capacity: usize,
    map: HashMap<i32, usize>, // key -> index of its node in `nodes`
    nodes: Vec<LruNode>,
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        todo!("nodes = two sentinels (HEAD at 0, TAIL at 1) linked to each other; empty map")
    }

    fn unlink(&mut self, i: usize) {
        let (p, n) = (self.nodes[i].prev, self.nodes[i].next);
        self.nodes[p].next = n;
        self.nodes[n].prev = p;
    }

    fn push_front(&mut self, i: usize) {
        let first = self.nodes[HEAD].next;
        self.nodes[i].prev = HEAD;
        self.nodes[i].next = first;
        self.nodes[first].prev = i;
        self.nodes[HEAD].next = i;
    }

    /// The value for `key` (and mark it most recently used), or -1.
    pub fn get(&mut self, key: i32) -> i32 {
        todo!("look up the index, unlink it, push_front it, return its value; -1 if absent")
    }

    /// Insert or update `key`; evict the least recently used key when over capacity.
    pub fn put(&mut self, key: i32, value: i32) {
        todo!(
            "existing key: update + move to front; else reuse the TAIL.prev slot when full (remove its key) or push a new node"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_round_trip() {
        assert_eq!(to_vec(&from_vec(&[1, 2, 3])), vec![1, 2, 3]);
        assert_eq!(from_vec(&[]), None);
    }

    #[test]
    fn reverse_list_cases() {
        assert_eq!(
            to_vec(&Solution::reverse_list(from_vec(&[1, 2, 3, 4, 5]))),
            vec![5, 4, 3, 2, 1]
        );
        assert_eq!(
            to_vec(&Solution::reverse_list(from_vec(&[1, 2]))),
            vec![2, 1]
        );
        assert_eq!(Solution::reverse_list(None), None);
    }

    #[test]
    fn middle_node_cases() {
        assert_eq!(
            to_vec(&Solution::middle_node(from_vec(&[1, 2, 3, 4, 5]))),
            vec![3, 4, 5]
        );
        assert_eq!(
            to_vec(&Solution::middle_node(from_vec(&[1, 2, 3, 4, 5, 6]))),
            vec![4, 5, 6]
        );
        assert_eq!(to_vec(&Solution::middle_node(from_vec(&[1]))), vec![1]);
    }

    #[test]
    fn merge_two_lists_cases() {
        let merge =
            |a: &[i32], b: &[i32]| to_vec(&Solution::merge_two_lists(from_vec(a), from_vec(b)));
        assert_eq!(merge(&[1, 2, 4], &[1, 3, 4]), vec![1, 1, 2, 3, 4, 4]);
        assert_eq!(merge(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[], &[0]), vec![0]);
        assert_eq!(merge(&[5], &[1, 2]), vec![1, 2, 5]);
    }

    #[test]
    fn remove_nth_from_end_cases() {
        let remove = |a: &[i32], n: i32| to_vec(&Solution::remove_nth_from_end(from_vec(a), n));
        assert_eq!(remove(&[1, 2, 3, 4, 5], 2), vec![1, 2, 3, 5]);
        assert_eq!(remove(&[1], 1), Vec::<i32>::new());
        assert_eq!(remove(&[1, 2], 1), vec![1]);
        assert_eq!(remove(&[1, 2], 2), vec![2]);
    }

    #[test]
    fn find_duplicate_cases() {
        assert_eq!(Solution::find_duplicate(vec![1, 3, 4, 2, 2]), 2);
        assert_eq!(Solution::find_duplicate(vec![3, 1, 3, 4, 2]), 3);
        assert_eq!(Solution::find_duplicate(vec![3, 3, 3, 3, 3]), 3);
        assert_eq!(Solution::find_duplicate(vec![1, 1]), 1);
        assert_eq!(
            Solution::find_duplicate(vec![2, 5, 9, 6, 9, 3, 8, 9, 7, 1]),
            9
        );
    }

    #[test]
    fn lru_cache_leetcode_example() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        cache.put(3, 3); // evicts 2
        assert_eq!(cache.get(2), -1);
        cache.put(4, 4); // evicts 1
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }

    #[test]
    fn lru_cache_update_refreshes_recency() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        cache.put(1, 10); // update: 1 becomes the most recent
        cache.put(3, 3); // evicts 2, not 1
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(3), 3);
    }
}
