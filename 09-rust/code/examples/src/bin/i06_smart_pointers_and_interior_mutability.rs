//! Intermediate lesson 06 example — smart pointers: Box, Rc, RefCell, Cell, Weak,
//! Deref and Drop, plus a one-line preview of Arc and Mutex.
//!
//! Run it from `09-rust/code`:
//!     cargo run -p examples --bin i06_smart_pointers_and_interior_mutability

use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn sum(list: &List) -> i32 {
    match list {
        Cons(value, rest) => value + sum(rest),
        Nil => 0,
    }
}

/// A smart pointer of our own: it wraps a value and derefs to it.
struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn shout(text: &str) -> String {
    text.to_uppercase()
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  dropping {}", self.0);
    }
}

#[derive(Debug)]
struct Node {
    name: &'static str,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

/// Two of these pointing at each other can never be freed by reference counting.
struct Ring {
    name: &'static str,
    next: RefCell<Option<Rc<Ring>>>,
}

impl Drop for Ring {
    fn drop(&mut self) {
        println!("  dropping Ring {}", self.name);
    }
}

fn main() {
    println!("== 1. Box: one value on the heap ==");
    let boxed = Box::new(41);
    println!("  *boxed + 1 = {}", *boxed + 1);
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("  list = {list:?}");
    println!("  sum  = {}", sum(&list));
    println!(
        "  size_of::<Box<List>>() = {} bytes (always one pointer)",
        std::mem::size_of::<Box<List>>()
    );

    println!("== 2. Deref: smart pointers act like references ==");
    let name = MyBox(String::from("ferris"));
    println!("  shout(&name) = {}", shout(&name)); // &MyBox<String> -> &String -> &str
    println!("  name.len() = {}", name.len());

    println!("== 3. Drop: cleanup when the owner goes away ==");
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("  inner scope ends");
    }
    let c = Noisy("c");
    drop(c);
    println!("  main part continues");

    println!("== 4. Rc: shared ownership with a counter ==");
    let shared = Rc::new(String::from("shared text"));
    println!("  after new:      strong = {}", Rc::strong_count(&shared));
    let second = Rc::clone(&shared);
    {
        let third = Rc::clone(&shared);
        println!(
            "  two more:       strong = {} (third = {third})",
            Rc::strong_count(&shared)
        );
    }
    println!("  inner scope over: strong = {}", Rc::strong_count(&shared));
    drop(second);
    println!("  dropped second: strong = {}", Rc::strong_count(&shared));

    println!("== 5. Cell: change a Copy value through &self ==");
    let visits = Cell::new(0);
    let log_visit = || visits.set(visits.get() + 1); // only &visits is captured
    log_visit();
    log_visit();
    log_visit();
    println!("  visits = {}", visits.get());

    println!("== 6. RefCell: borrow rules checked at run time ==");
    let cell = RefCell::new(vec![1, 2, 3]);
    cell.borrow_mut().push(4);
    {
        let a = cell.borrow();
        let b = cell.borrow();
        println!("  two readers at once: {} and {}", a.len(), b.len());
    }
    println!(
        "  try_borrow_mut while free: {}",
        cell.try_borrow_mut().is_ok()
    );
    let reader = cell.borrow();
    println!(
        "  try_borrow_mut with a reader alive: {}",
        cell.try_borrow_mut().is_ok()
    );
    drop(reader);

    println!("== 7. Rc<RefCell<T>>: shared and mutable ==");
    let account = Rc::new(RefCell::new(100));
    let owner_a = Rc::clone(&account);
    let owner_b = Rc::clone(&account);
    *owner_a.borrow_mut() += 50;
    *owner_b.borrow_mut() -= 30;
    println!("  balance seen by everyone: {}", account.borrow());

    println!("== 8. Weak: a parent link that does not keep the parent alive ==");
    let leaf = Rc::new(Node {
        name: "leaf",
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    println!(
        "  leaf parent before: {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name)
    );
    {
        let branch = Rc::new(Node {
            name: "branch",
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!(
            "  leaf parent now:    {:?}",
            leaf.parent.borrow().upgrade().map(|p| p.name)
        );
        println!(
            "  branch: strong = {}, weak = {}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!(
            "  leaf:   strong = {}, weak = {}",
            Rc::strong_count(&leaf),
            Rc::weak_count(&leaf)
        );
        println!("  branch has {} child(ren)", branch.children.borrow().len());
    }
    println!(
        "  branch went out of scope; leaf parent: {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name)
    );
    println!("  leaf strong = {}", Rc::strong_count(&leaf));

    println!("== 9. a reference cycle leaks (no Weak involved) ==");
    {
        let one = Rc::new(Ring {
            name: "one",
            next: RefCell::new(None),
        });
        let two = Rc::new(Ring {
            name: "two",
            next: RefCell::new(Some(Rc::clone(&one))),
        });
        *one.next.borrow_mut() = Some(Rc::clone(&two)); // one -> two -> one
        println!(
            "  strong counts: one = {}, two = {}",
            Rc::strong_count(&one),
            Rc::strong_count(&two)
        );
    }
    println!("  scope over: no 'dropping' line was printed, both Rings leaked");

    println!("== 10. Arc + Mutex: the thread-safe versions (preview) ==");
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for i in 1..=4 {
        let total = Arc::clone(&total);
        handles.push(thread::spawn(move || {
            *total.lock().unwrap() += i;
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "  sum of 1..=4 computed by 4 threads: {}",
        total.lock().unwrap()
    );
    println!("== done ==");
}
