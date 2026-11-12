//! Lesson i06 — Smart pointers and interior mutability (solutions). Reference solutions.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// A singly linked list of `i32`; the `Box` makes the recursive type finite.
#[derive(Debug)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// Provided helper: build a list from a slice (first element becomes the head).
pub fn list_from(items: &[i32]) -> List {
    match items.split_first() {
        Some((first, rest)) => List::Cons(*first, Box::new(list_from(rest))),
        None => List::Nil,
    }
}

/// Exercise 1: add up every value in the list (recursion through the `Box`).
pub fn list_sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + list_sum(rest),
        List::Nil => 0,
    }
}

/// Exercise 2: return the strong count of an `Rc` at three moments:
/// (just created, after two clones exist, after one clone is dropped).
pub fn rc_counts() -> (usize, usize, usize) {
    let a = Rc::new(String::from("shared"));
    let first = Rc::strong_count(&a);
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);
    let second = Rc::strong_count(&a);
    drop(b);
    let third = Rc::strong_count(&a);
    drop(c);
    (first, second, third)
}

/// Exercise 3: a visit counter that can be bumped through a *shared* reference.
pub struct Visits {
    count: Cell<u32>,
}

impl Visits {
    pub fn new() -> Self {
        Visits {
            count: Cell::new(0),
        }
    }

    /// Add one visit and return the new total. Note `&self`, not `&mut self`.
    pub fn visit(&self) -> u32 {
        self.count.set(self.count.get() + 1);
        self.count.get()
    }
}

impl Default for Visits {
    fn default() -> Self {
        Self::new()
    }
}

/// Exercise 4: move `amount` between two shared balances.
/// Return `Err` with a message (and change nothing) if `from` holds less than `amount`.
pub fn transfer(from: &Rc<RefCell<i64>>, to: &Rc<RefCell<i64>>, amount: i64) -> Result<(), String> {
    if *from.borrow() < amount {
        return Err(format!(
            "insufficient funds: have {}, need {amount}",
            from.borrow()
        ));
    }
    // Subtract and add in separate statements so the two borrows never overlap
    // (this also makes a transfer from an account to itself safe).
    *from.borrow_mut() -= amount;
    *to.borrow_mut() += amount;
    Ok(())
}

/// A tree node: children are owned (`Rc`), the parent link is `Weak` (no cycle).
#[derive(Debug)]
pub struct Node {
    pub value: i32,
    pub parent: RefCell<Weak<Node>>,
    pub children: RefCell<Vec<Rc<Node>>>,
}

/// Provided helper: a node with no parent and no children.
pub fn new_node(value: i32) -> Rc<Node> {
    Rc::new(Node {
        value,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Exercise 5a: create a child with `value`, link it both ways, return it.
pub fn add_child(parent: &Rc<Node>, value: i32) -> Rc<Node> {
    let child = new_node(value);
    parent.children.borrow_mut().push(Rc::clone(&child));
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    child
}

/// Exercise 5b: number of ancestors above `node` (the root has depth 0).
pub fn depth(node: &Rc<Node>) -> usize {
    match node.parent.borrow().upgrade() {
        Some(parent) => 1 + depth(&parent),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_list_sum() {
        assert_eq!(list_sum(&list_from(&[1, 2, 3, 4])), 10);
        assert_eq!(list_sum(&list_from(&[])), 0);
        assert_eq!(list_sum(&list_from(&[-5, 5, 7])), 7);
    }

    #[test]
    fn ex2_rc_counts() {
        assert_eq!(rc_counts(), (1, 3, 2));
    }

    #[test]
    fn ex3_visits() {
        let v = Visits::new();
        assert_eq!(v.visit(), 1);
        assert_eq!(v.visit(), 2);
        let r1 = &v;
        let r2 = &v; // two shared references, both may bump
        assert_eq!(r1.visit(), 3);
        assert_eq!(r2.visit(), 4);
    }

    #[test]
    fn ex4_transfer() {
        let a = Rc::new(RefCell::new(100));
        let b = Rc::new(RefCell::new(5));
        let a_alias = Rc::clone(&a);
        assert_eq!(transfer(&a, &b, 30), Ok(()));
        assert_eq!((*a_alias.borrow(), *b.borrow()), (70, 35));
        let err = transfer(&a, &b, 500);
        assert!(err.is_err());
        assert_eq!((*a.borrow(), *b.borrow()), (70, 35)); // unchanged on failure
    }

    #[test]
    fn ex4_transfer_to_self() {
        // moving money from an account to itself must not panic (two borrow_mut on one cell)
        let a = Rc::new(RefCell::new(10));
        assert_eq!(transfer(&a, &Rc::clone(&a), 4), Ok(()));
        assert_eq!(*a.borrow(), 10);
    }

    #[test]
    fn ex5_tree() {
        let root = new_node(1);
        let mid = add_child(&root, 2);
        let leaf = add_child(&mid, 3);
        assert_eq!(depth(&root), 0);
        assert_eq!(depth(&mid), 1);
        assert_eq!(depth(&leaf), 2);
        assert_eq!(root.children.borrow().len(), 1);
        assert_eq!(leaf.parent.borrow().upgrade().map(|p| p.value), Some(2));
        // the parent link is weak: it does not add to the strong count
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1);
        assert_eq!(Rc::strong_count(&mid), 2); // `mid` itself + root's children list
    }
}
