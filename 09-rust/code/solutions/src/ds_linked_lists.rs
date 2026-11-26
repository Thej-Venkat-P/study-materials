//! DS lesson 09 — Linked lists in Rust (reference solutions).

#![allow(clippy::ptr_arg)] // LeetCode's signatures hand us owned `Option<Box<ListNode>>`; we keep them exactly

use std::collections::HashMap;

/// LeetCode's singly linked list node, verbatim.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

/// Build a list from a slice, in order (empty slice -> `None`).
pub fn from_vec(values: &[i32]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &val in values.iter().rev() {
        head = Some(Box::new(ListNode { val, next: head })); // build from the back, no tail pointer needed
    }
    head
}

/// Collect a list into a `Vec` (a shared walk: the list is not consumed).
pub fn to_vec(head: &Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut cur = head;
    while let Some(node) = cur {
        out.push(node.val);
        cur = &node.next;
    }
    out
}

pub struct Solution;

impl Solution {
    /// LeetCode 206 — Reverse Linked List.
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let (mut prev, mut cur) = (None, head);
        while let Some(mut node) = cur {
            cur = node.next.take(); // detach the rest first ...
            node.next = prev; // ... then point this node backwards
            prev = Some(node);
        }
        prev
    }

    /// LeetCode 21 — Merge Two Sorted Lists.
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut l1, mut l2) = (list1, list2);
        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;
        while let (Some(a), Some(b)) = (&l1, &l2) {
            let src = if a.val <= b.val { &mut l1 } else { &mut l2 };
            let mut node = src.take().unwrap();
            *src = node.next.take(); // the source list advances
            tail.next = Some(node);
            tail = tail.next.as_mut().unwrap();
        }
        tail.next = l1.or(l2); // at most one of them is left: append it whole
        dummy.next
    }

    /// LeetCode 876 — Middle of the Linked List (the second middle for even lengths).
    pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // Fast pointer: shared references only, two nodes per step. `steps` counts the slow pointer's moves.
        let (mut fast, mut steps) = (head.as_ref(), 0);
        while let Some(f) = fast {
            match f.next.as_ref() {
                Some(n) => {
                    fast = n.next.as_ref();
                    steps += 1;
                }
                None => break,
            }
        }
        // Slow pointer: now move `steps` nodes forward by taking ownership.
        let mut cur = head;
        for _ in 0..steps {
            cur = cur.unwrap().next;
        }
        cur
    }

    /// LeetCode 19 — Remove Nth Node From End of List.
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode { val: 0, next: head });
        let mut len = 0;
        let mut cur = &dummy.next;
        while let Some(node) = cur {
            len += 1;
            cur = &node.next;
        }
        // Walk to the node just before the one to remove (the dummy when removing the head).
        let mut before = &mut dummy;
        for _ in 0..len - n as usize {
            before = before.next.as_mut().unwrap();
        }
        let removed = before.next.take();
        before.next = removed.and_then(|node| node.next);
        dummy.next
    }

    /// LeetCode 2 — Add Two Numbers (digits stored in reverse order).
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut a, mut b, mut carry) = (l1, l2, 0);
        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;
        while a.is_some() || b.is_some() || carry > 0 {
            let mut sum = carry;
            if let Some(node) = a {
                sum += node.val;
                a = node.next;
            }
            if let Some(node) = b {
                sum += node.val;
                b = node.next;
            }
            carry = sum / 10;
            tail.next = Some(Box::new(ListNode::new(sum % 10)));
            tail = tail.next.as_mut().unwrap();
        }
        dummy.next
    }
}

const HEAD: usize = 0; // sentinel before the most recently used node
const TAIL: usize = 1; // sentinel after the least recently used node

struct Node {
    key: i32,
    val: i32,
    prev: usize,
    next: usize,
}

/// LeetCode 146 — LRU Cache: a `HashMap` from key to slot, and a doubly linked list of slots in a `Vec`.
pub struct LRUCache {
    cap: usize,
    map: HashMap<i32, usize>,
    nodes: Vec<Node>, // slots 0 and 1 are the sentinels; links are indices, not pointers
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        let sentinel = |prev, next| Node {
            key: 0,
            val: 0,
            prev,
            next,
        };
        LRUCache {
            cap: capacity as usize,
            map: HashMap::new(),
            nodes: vec![sentinel(HEAD, TAIL), sentinel(HEAD, TAIL)],
        }
    }

    /// Detach slot `i` from the list.
    fn unlink(&mut self, i: usize) {
        let (prev, next) = (self.nodes[i].prev, self.nodes[i].next);
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
    }

    /// Insert slot `i` right after the head sentinel: it becomes the most recently used.
    fn push_front(&mut self, i: usize) {
        let first = self.nodes[HEAD].next;
        self.nodes[i].prev = HEAD;
        self.nodes[i].next = first;
        self.nodes[HEAD].next = i;
        self.nodes[first].prev = i;
    }

    pub fn get(&mut self, key: i32) -> i32 {
        match self.map.get(&key) {
            Some(&i) => {
                self.unlink(i);
                self.push_front(i); // a read makes it the most recently used
                self.nodes[i].val
            }
            None => -1,
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.cap == 0 {
            return;
        }
        if let Some(&i) = self.map.get(&key) {
            self.nodes[i].val = value;
            self.unlink(i);
            self.push_front(i);
            return;
        }
        let i = if self.map.len() == self.cap {
            // Full: recycle the slot of the least recently used node.
            let last = self.nodes[TAIL].prev;
            self.unlink(last);
            self.map.remove(&self.nodes[last].key);
            self.nodes[last].key = key;
            self.nodes[last].val = value;
            last
        } else {
            self.nodes.push(Node {
                key,
                val: value,
                prev: HEAD,
                next: TAIL,
            });
            self.nodes.len() - 1
        };
        self.map.insert(key, i);
        self.push_front(i);
    }

    /// Not part of LeetCode: the keys from most to least recently used (used by the tests).
    pub fn keys_by_recency(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut i = self.nodes[HEAD].next;
        while i != TAIL {
            out.push(self.nodes[i].key);
            i = self.nodes[i].next;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_helpers() {
        assert_eq!(to_vec(&from_vec(&[1, 2, 3])), vec![1, 2, 3]);
        assert_eq!(to_vec(&from_vec(&[])), Vec::<i32>::new());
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
        assert_eq!(to_vec(&Solution::reverse_list(from_vec(&[7]))), vec![7]);
        assert_eq!(Solution::reverse_list(None), None);
    }

    #[test]
    fn merge_two_lists_cases() {
        let merged = Solution::merge_two_lists(from_vec(&[1, 2, 4]), from_vec(&[1, 3, 4]));
        assert_eq!(to_vec(&merged), vec![1, 1, 2, 3, 4, 4]);
        assert_eq!(Solution::merge_two_lists(None, None), None);
        assert_eq!(
            to_vec(&Solution::merge_two_lists(None, from_vec(&[0]))),
            vec![0]
        );
        let merged = Solution::merge_two_lists(from_vec(&[5, 6, 7]), from_vec(&[1, 2]));
        assert_eq!(to_vec(&merged), vec![1, 2, 5, 6, 7]);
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
        assert_eq!(to_vec(&Solution::middle_node(from_vec(&[9]))), vec![9]);
        assert_eq!(to_vec(&Solution::middle_node(from_vec(&[1, 2]))), vec![2]);
    }

    #[test]
    fn remove_nth_from_end_cases() {
        let l = || from_vec(&[1, 2, 3, 4, 5]);
        assert_eq!(
            to_vec(&Solution::remove_nth_from_end(l(), 2)),
            vec![1, 2, 3, 5]
        );
        assert_eq!(
            to_vec(&Solution::remove_nth_from_end(l(), 5)),
            vec![2, 3, 4, 5]
        );
        assert_eq!(
            to_vec(&Solution::remove_nth_from_end(l(), 1)),
            vec![1, 2, 3, 4]
        );
        assert_eq!(Solution::remove_nth_from_end(from_vec(&[1]), 1), None);
    }

    #[test]
    fn add_two_numbers_cases() {
        let sum = Solution::add_two_numbers(from_vec(&[2, 4, 3]), from_vec(&[5, 6, 4]));
        assert_eq!(to_vec(&sum), vec![7, 0, 8]);
        let sum = Solution::add_two_numbers(from_vec(&[9, 9, 9, 9]), from_vec(&[1]));
        assert_eq!(to_vec(&sum), vec![0, 0, 0, 0, 1]);
        let sum = Solution::add_two_numbers(from_vec(&[0]), from_vec(&[0]));
        assert_eq!(to_vec(&sum), vec![0]);
        let sum = Solution::add_two_numbers(from_vec(&[5]), from_vec(&[5]));
        assert_eq!(to_vec(&sum), vec![0, 1]);
    }

    #[test]
    fn lru_cache_example() {
        let mut c = LRUCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), 1);
        c.put(3, 3); // evicts key 2
        assert_eq!(c.get(2), -1);
        c.put(4, 4); // evicts key 1
        assert_eq!(c.get(1), -1);
        assert_eq!(c.get(3), 3);
        assert_eq!(c.get(4), 4);
        assert_eq!(c.keys_by_recency(), vec![4, 3]);
    }

    #[test]
    fn lru_cache_updates_and_capacity_one() {
        let mut c = LRUCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        c.put(1, 11); // an update makes key 1 the most recent
        c.put(3, 30); // so key 2 is evicted
        assert_eq!((c.get(1), c.get(2), c.get(3)), (11, -1, 30));
        let mut one = LRUCache::new(1);
        one.put(5, 50);
        one.put(6, 60);
        assert_eq!((one.get(5), one.get(6)), (-1, 60));
        let mut zero = LRUCache::new(0);
        zero.put(1, 1);
        assert_eq!(zero.get(1), -1);
        // a long run keeps the structure consistent
        let mut big = LRUCache::new(3);
        for i in 0..100 {
            big.put(i, i * 2);
        }
        assert_eq!(big.keys_by_recency(), vec![99, 98, 97]);
        assert_eq!(big.get(97), 194);
        assert_eq!(big.keys_by_recency(), vec![97, 99, 98]);
    }
}
