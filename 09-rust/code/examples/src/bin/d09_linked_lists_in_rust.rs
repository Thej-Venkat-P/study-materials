//! DS lesson 09 — Linked lists in Rust.
//! Run: cargo run -p examples --bin d09_linked_lists_in_rust

use std::cell::RefCell;
use std::collections::{HashMap, LinkedList};
use std::rc::{Rc, Weak};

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

fn from_vec(values: &[i32]) -> Option<Box<ListNode>> {
    let mut head = None;
    for &val in values.iter().rev() {
        head = Some(Box::new(ListNode { val, next: head }));
    }
    head
}

fn to_vec(head: &Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = Vec::new();
    let mut cur = head;
    while let Some(node) = cur {
        out.push(node.val);
        cur = &node.next;
    }
    out
}

fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let (mut prev, mut cur) = (None, head);
    while let Some(mut node) = cur {
        cur = node.next.take();
        node.next = prev;
        prev = Some(node);
    }
    prev
}

fn merge_two_lists(a: Option<Box<ListNode>>, b: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let (mut l1, mut l2) = (a, b);
    let mut dummy = ListNode::new(0);
    let mut tail = &mut dummy;
    while let (Some(x), Some(y)) = (&l1, &l2) {
        let src = if x.val <= y.val { &mut l1 } else { &mut l2 };
        let mut node = src.take().unwrap();
        *src = node.next.take();
        tail.next = Some(node);
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = l1.or(l2);
    dummy.next
}

/// Slow and fast pointers: the fast one walks two nodes per step with shared references.
fn middle_index(head: &Option<Box<ListNode>>) -> usize {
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
    steps
}

fn remove_nth_from_end(head: Option<Box<ListNode>>, n: usize) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode { val: 0, next: head });
    let mut len = 0;
    let mut cur = &dummy.next;
    while let Some(node) = cur {
        len += 1;
        cur = &node.next;
    }
    let mut before = &mut dummy;
    for _ in 0..len - n {
        before = before.next.as_mut().unwrap();
    }
    let removed = before.next.take();
    before.next = removed.and_then(|node| node.next);
    dummy.next
}

/// Append at the tail with a cursor of type `&mut Option<Box<ListNode>>` that always points at an empty slot.
fn push_back(head: &mut Option<Box<ListNode>>, val: i32) {
    let mut cur = head;
    while cur.is_some() {
        cur = &mut cur.as_mut().unwrap().next;
    }
    *cur = Some(Box::new(ListNode::new(val)));
}

/// Drop a list without recursion (the default drop recurses once per node).
fn drop_iteratively(head: Option<Box<ListNode>>) {
    let mut cur = head;
    while let Some(mut node) = cur {
        cur = node.next.take();
    }
}

// --- a doubly linked list with Rc / RefCell / Weak ---
struct DNode {
    val: i32,
    next: Option<Rc<RefCell<DNode>>>,
    prev: Option<Weak<RefCell<DNode>>>, // Weak: a strong back-pointer would make a cycle and leak
}

#[derive(Default)]
struct DList {
    head: Option<Rc<RefCell<DNode>>>,
    tail: Option<Rc<RefCell<DNode>>>,
}

impl DList {
    fn push_back(&mut self, val: i32) {
        let node = Rc::new(RefCell::new(DNode {
            val,
            next: None,
            prev: None,
        }));
        match self.tail.take() {
            Some(old) => {
                node.borrow_mut().prev = Some(Rc::downgrade(&old));
                old.borrow_mut().next = Some(Rc::clone(&node));
            }
            None => self.head = Some(Rc::clone(&node)),
        }
        self.tail = Some(node);
    }

    fn forward(&self) -> Vec<i32> {
        let (mut out, mut cur) = (Vec::new(), self.head.clone());
        while let Some(n) = cur {
            out.push(n.borrow().val);
            cur = n.borrow().next.clone();
        }
        out
    }

    fn backward(&self) -> Vec<i32> {
        let (mut out, mut cur) = (Vec::new(), self.tail.clone());
        while let Some(n) = cur {
            out.push(n.borrow().val);
            cur = n.borrow().prev.as_ref().and_then(Weak::upgrade);
        }
        out
    }
}

// --- an LRU cache with an index arena (see the solutions module for the exercise version) ---
const HEAD: usize = 0;
const TAIL: usize = 1;

struct Slot {
    key: i32,
    val: i32,
    prev: usize,
    next: usize,
}

struct Lru {
    cap: usize,
    map: HashMap<i32, usize>,
    slots: Vec<Slot>,
}

impl Lru {
    fn new(cap: usize) -> Self {
        let s = |prev, next| Slot {
            key: 0,
            val: 0,
            prev,
            next,
        };
        Lru {
            cap,
            map: HashMap::new(),
            slots: vec![s(HEAD, TAIL), s(HEAD, TAIL)],
        }
    }

    fn unlink(&mut self, i: usize) {
        let (p, n) = (self.slots[i].prev, self.slots[i].next);
        self.slots[p].next = n;
        self.slots[n].prev = p;
    }

    fn push_front(&mut self, i: usize) {
        let first = self.slots[HEAD].next;
        self.slots[i].prev = HEAD;
        self.slots[i].next = first;
        self.slots[HEAD].next = i;
        self.slots[first].prev = i;
    }

    fn get(&mut self, key: i32) -> Option<i32> {
        let i = *self.map.get(&key)?;
        self.unlink(i);
        self.push_front(i);
        Some(self.slots[i].val)
    }

    fn put(&mut self, key: i32, val: i32) {
        if let Some(&i) = self.map.get(&key) {
            self.slots[i].val = val;
            self.unlink(i);
            self.push_front(i);
            return;
        }
        let i = if self.map.len() == self.cap {
            let last = self.slots[TAIL].prev;
            self.unlink(last);
            self.map.remove(&self.slots[last].key);
            self.slots[last].key = key;
            self.slots[last].val = val;
            last
        } else {
            self.slots.push(Slot {
                key,
                val,
                prev: HEAD,
                next: TAIL,
            });
            self.slots.len() - 1
        };
        self.map.insert(key, i);
        self.push_front(i);
    }

    fn order(&self) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        let mut i = self.slots[HEAD].next;
        while i != TAIL {
            out.push((self.slots[i].key, self.slots[i].val));
            i = self.slots[i].next;
        }
        out
    }
}

fn main() {
    println!("== 1. LeetCode's ListNode ==");
    let small = from_vec(&[1, 2]);
    println!("  {small:?}");
    println!("  as a Vec: {:?}", to_vec(&from_vec(&[3, 1, 4, 1, 5])));
    println!(
        "  size of ListNode = {} bytes, of Option<Box<ListNode>> = {} bytes",
        size_of::<ListNode>(),
        size_of::<Option<Box<ListNode>>>()
    );

    println!("== 2. traversal with shared references ==");
    let list = from_vec(&[4, 8, 15, 16, 23, 42]);
    let (mut len, mut sum, mut cur) = (0, 0, &list);
    while let Some(node) = cur {
        len += 1;
        sum += node.val;
        cur = &node.next;
    }
    println!(
        "  len = {len}, sum = {sum}, list still usable: {:?}",
        to_vec(&list)
    );

    println!("== 3. reversing with take() ==");
    let rev = reverse_list(from_vec(&[1, 2, 3, 4, 5]));
    println!("  reversed: {:?}", to_vec(&rev));

    println!("== 4. merging two sorted lists ==");
    let merged = merge_two_lists(from_vec(&[1, 2, 4]), from_vec(&[1, 3, 4, 9]));
    println!("  merged: {:?}", to_vec(&merged));

    println!("== 5. fast and slow pointers ==");
    for v in [vec![1, 2, 3, 4, 5], vec![1, 2, 3, 4, 5, 6], vec![9]] {
        let l = from_vec(&v);
        let idx = middle_index(&l);
        println!("  {v:?}: middle index = {idx}, value = {}", v[idx]);
    }

    println!("== 6. removing the n-th node from the end, and appending at the tail ==");
    println!(
        "  remove 2nd from end of [1,2,3,4,5]: {:?}",
        to_vec(&remove_nth_from_end(from_vec(&[1, 2, 3, 4, 5]), 2))
    );
    println!(
        "  remove 5th from end (the head):    {:?}",
        to_vec(&remove_nth_from_end(from_vec(&[1, 2, 3, 4, 5]), 5))
    );
    let mut grown = None;
    for v in [10, 20, 30] {
        push_back(&mut grown, v);
    }
    println!("  push_back 10, 20, 30: {:?}", to_vec(&grown));

    println!("== 7. dropping a very long list ==");
    let mut long = None;
    for v in 0..1_000_000 {
        long = Some(Box::new(ListNode { val: v, next: long }));
    }
    drop_iteratively(long);
    println!("  dropped 1,000,000 nodes iteratively, no stack overflow");

    println!("== 8. std::collections::LinkedList ==");
    let mut ll: LinkedList<i32> = LinkedList::new();
    ll.push_back(2);
    ll.push_back(3);
    ll.push_front(1);
    println!(
        "  list = {ll:?}, front = {:?}, back = {:?}, len = {}",
        ll.front(),
        ll.back(),
        ll.len()
    );
    let mut tail = ll.split_off(1);
    println!("  split_off(1): head part = {ll:?}, tail part = {tail:?}");
    ll.append(&mut tail);
    println!(
        "  append back: {ll:?} (other list now empty: {})",
        tail.is_empty()
    );
    println!(
        "  pop_front = {:?}, pop_back = {:?}",
        ll.pop_front(),
        ll.pop_back()
    );

    println!("== 9. a doubly linked list with Rc, RefCell and Weak ==");
    let mut dl = DList::default();
    for v in [1, 2, 3] {
        dl.push_back(v);
    }
    println!(
        "  forward = {:?}, backward = {:?}",
        dl.forward(),
        dl.backward()
    );
    let second = dl.head.as_ref().unwrap().borrow().next.clone().unwrap();
    println!(
        "  middle node: strong = {}, weak = {}",
        Rc::strong_count(&second),
        Rc::weak_count(&second)
    );

    println!("== 10. an LRU cache: HashMap + index arena ==");
    let mut lru = Lru::new(2);
    lru.put(1, 10);
    lru.put(2, 20);
    println!("  after put 1, put 2:          {:?}", lru.order());
    println!(
        "  get(1) = {:?}                  {:?}",
        lru.get(1),
        lru.order()
    );
    lru.put(3, 30);
    println!("  put 3 evicts key 2:          {:?}", lru.order());
    println!("  get(2) = {:?}", lru.get(2));
    lru.put(1, 11);
    println!("  put 1 again updates in place: {:?}", lru.order());
    println!(
        "  arena holds {} slots (2 sentinels + {} entries)",
        lru.slots.len(),
        lru.slots.len() - 2
    );
}
