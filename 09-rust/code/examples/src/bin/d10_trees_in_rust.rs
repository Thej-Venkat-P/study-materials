//! DS lesson 10 — Trees in Rust.
//! Run: cargo run -p examples --bin d10_trees_in_rust

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

/// LeetCode's binary tree node, verbatim.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

// In the examples we shorten the LeetCode type; the judge's signatures spell it out.
type Link = Option<Rc<RefCell<TreeNode>>>;

/// Build a tree from LeetCode's level-order notation (`None` = null).
fn from_level_order(values: &[Option<i32>]) -> Link {
    let first = (*values.first()?)?;
    let root = Rc::new(RefCell::new(TreeNode::new(first)));
    let mut queue = VecDeque::from([Rc::clone(&root)]);
    let mut i = 1;
    while let Some(node) = queue.pop_front() {
        if i >= values.len() {
            break;
        }
        for side in 0..2 {
            if i >= values.len() {
                break;
            }
            if let Some(v) = values[i] {
                let child = Rc::new(RefCell::new(TreeNode::new(v)));
                if side == 0 {
                    node.borrow_mut().left = Some(Rc::clone(&child));
                } else {
                    node.borrow_mut().right = Some(Rc::clone(&child));
                }
                queue.push_back(child);
            }
            i += 1;
        }
    }
    Some(root)
}

/// Serialise back to level order, trailing nulls trimmed.
fn to_level_order(root: &Link) -> Vec<Option<i32>> {
    let mut out = Vec::new();
    let mut queue = VecDeque::from([root.clone()]);
    while let Some(slot) = queue.pop_front() {
        match slot {
            Some(node) => {
                out.push(Some(node.borrow().val));
                queue.push_back(node.borrow().left.clone());
                queue.push_back(node.borrow().right.clone());
            }
            None => out.push(None),
        }
    }
    while out.last() == Some(&None) {
        out.pop();
    }
    out
}

/// Parse `"3 9 20 null null 15 7"`, the way LeetCode prints trees.
fn tree(text: &str) -> Link {
    let values: Vec<Option<i32>> = text.split_whitespace().map(|t| t.parse().ok()).collect();
    from_level_order(&values)
}

fn show(values: &[Option<i32>]) -> String {
    let parts: Vec<String> = values
        .iter()
        .map(|v| v.map_or("null".to_string(), |x| x.to_string()))
        .collect();
    format!("[{}]", parts.join(", "))
}

// ---- recursive traversals: the shape of the tree writes the code ----
fn preorder(node: &Link, out: &mut Vec<i32>) {
    if let Some(rc) = node {
        let n = rc.borrow();
        out.push(n.val); // root first
        preorder(&n.left, out);
        preorder(&n.right, out);
    }
}

fn inorder(node: &Link, out: &mut Vec<i32>) {
    if let Some(rc) = node {
        let n = rc.borrow();
        inorder(&n.left, out);
        out.push(n.val); // root between its subtrees
        inorder(&n.right, out);
    }
}

fn postorder(node: &Link, out: &mut Vec<i32>) {
    if let Some(rc) = node {
        let n = rc.borrow();
        postorder(&n.left, out);
        postorder(&n.right, out);
        out.push(n.val); // root last
    }
}

// ---- iterative versions: an explicit stack of `Rc` handles ----
fn preorder_iter(root: &Link) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack: Vec<Rc<RefCell<TreeNode>>> = root.iter().cloned().collect();
    while let Some(node) = stack.pop() {
        let n = node.borrow();
        out.push(n.val);
        if let Some(r) = &n.right {
            stack.push(Rc::clone(r)); // right first, so left is popped first
        }
        if let Some(l) = &n.left {
            stack.push(Rc::clone(l));
        }
    }
    out
}

fn inorder_iter(root: &Link) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack: Vec<Rc<RefCell<TreeNode>>> = Vec::new();
    let mut cur = root.clone();
    while cur.is_some() || !stack.is_empty() {
        while let Some(node) = cur {
            cur = node.borrow().left.clone();
            stack.push(node);
        }
        let node = stack.pop().unwrap();
        out.push(node.borrow().val);
        cur = node.borrow().right.clone();
    }
    out
}

fn postorder_iter(root: &Link) -> Vec<i32> {
    // preorder with the children swapped (root, right, left), reversed, is postorder
    let mut out = Vec::new();
    let mut stack: Vec<Rc<RefCell<TreeNode>>> = root.iter().cloned().collect();
    while let Some(node) = stack.pop() {
        let n = node.borrow();
        out.push(n.val);
        if let Some(l) = &n.left {
            stack.push(Rc::clone(l));
        }
        if let Some(r) = &n.right {
            stack.push(Rc::clone(r));
        }
    }
    out.reverse();
    out
}

fn level_order(root: &Link) -> Vec<Vec<i32>> {
    let mut levels = Vec::new();
    let mut queue: VecDeque<Rc<RefCell<TreeNode>>> = root.iter().cloned().collect();
    while !queue.is_empty() {
        let mut level = Vec::new();
        for _ in 0..queue.len() {
            let node = queue.pop_front().unwrap();
            let n = node.borrow();
            level.push(n.val);
            queue.extend(n.left.iter().cloned());
            queue.extend(n.right.iter().cloned());
        }
        levels.push(level);
    }
    levels
}

fn max_depth(root: &Link) -> i32 {
    match root {
        None => 0,
        Some(rc) => {
            let n = rc.borrow();
            1 + max_depth(&n.left).max(max_depth(&n.right))
        }
    }
}

// ---- BST on the LeetCode node ----
fn insert_into_bst(root: Link, val: i32) -> Link {
    let new = Rc::new(RefCell::new(TreeNode::new(val)));
    let Some(root_rc) = root else {
        return Some(new);
    };
    let mut cur = Rc::clone(&root_rc);
    loop {
        let next = {
            let mut n = cur.borrow_mut();
            let slot = if val < n.val {
                &mut n.left
            } else {
                &mut n.right
            };
            match slot {
                Some(child) => Rc::clone(child),
                None => {
                    *slot = Some(new);
                    break;
                }
            }
        };
        cur = next;
    }
    Some(root_rc)
}

fn search_bst(root: &Link, val: i32) -> Link {
    let mut cur = root.clone();
    while let Some(node) = cur {
        let n = node.borrow();
        if n.val == val {
            drop(n);
            return Some(node);
        }
        cur = if val < n.val {
            n.left.clone()
        } else {
            n.right.clone()
        };
    }
    None
}

/// The wrong check: compares each node with its parent only.
fn is_bst_wrong(node: &Link) -> bool {
    match node {
        None => true,
        Some(rc) => {
            let n = rc.borrow();
            let left_ok = n.left.as_ref().is_none_or(|l| l.borrow().val < n.val);
            let right_ok = n.right.as_ref().is_none_or(|r| r.borrow().val > n.val);
            left_ok && right_ok && is_bst_wrong(&n.left) && is_bst_wrong(&n.right)
        }
    }
}

/// The right check: bounds inherited from every ancestor.
fn is_bst(node: &Link, low: Option<i32>, high: Option<i32>) -> bool {
    match node {
        None => true,
        Some(rc) => {
            let n = rc.borrow();
            low.is_none_or(|lo| n.val > lo)
                && high.is_none_or(|hi| n.val < hi)
                && is_bst(&n.left, low, Some(n.val))
                && is_bst(&n.right, Some(n.val), high)
        }
    }
}

// ---- an owned tree: Box children, no Rc, no RefCell ----
struct Node {
    val: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

#[derive(Default)]
struct BoxBst {
    root: Option<Box<Node>>,
    len: usize,
}

impl BoxBst {
    fn insert(&mut self, val: i32) -> bool {
        let mut cur = &mut self.root;
        while let Some(node) = cur {
            if val == node.val {
                return false; // a set: duplicates ignored
            }
            cur = if val < node.val {
                &mut node.left
            } else {
                &mut node.right
            };
        }
        *cur = Some(Box::new(Node {
            val,
            left: None,
            right: None,
        }));
        self.len += 1;
        true
    }

    fn contains(&self, val: i32) -> bool {
        let mut cur = self.root.as_deref();
        while let Some(node) = cur {
            if val == node.val {
                return true;
            }
            cur = if val < node.val {
                node.left.as_deref()
            } else {
                node.right.as_deref()
            };
        }
        false
    }

    fn height(node: &Option<Box<Node>>) -> usize {
        match node {
            None => 0,
            Some(n) => 1 + Self::height(&n.left).max(Self::height(&n.right)),
        }
    }

    fn inorder(&self) -> Vec<i32> {
        fn go(node: &Option<Box<Node>>, out: &mut Vec<i32>) {
            if let Some(n) = node {
                go(&n.left, out);
                out.push(n.val);
                go(&n.right, out);
            }
        }
        let mut out = Vec::new();
        go(&self.root, &mut out);
        out
    }
}

// ---- an arena tree: nodes in a Vec, children and parent are indices ----
#[derive(Debug)]
struct ANode {
    val: i32,
    left: Option<usize>,
    right: Option<usize>,
    parent: Option<usize>,
}

#[derive(Default)]
struct ArenaBst {
    nodes: Vec<ANode>,
}

impl ArenaBst {
    fn insert(&mut self, val: i32) -> usize {
        let id = self.nodes.len();
        let mut parent = None;
        let mut cur = if id == 0 { None } else { Some(0) };
        while let Some(i) = cur {
            parent = Some(i);
            cur = if val < self.nodes[i].val {
                self.nodes[i].left
            } else {
                self.nodes[i].right
            };
        }
        self.nodes.push(ANode {
            val,
            left: None,
            right: None,
            parent,
        });
        if let Some(p) = parent {
            if val < self.nodes[p].val {
                self.nodes[p].left = Some(id);
            } else {
                self.nodes[p].right = Some(id);
            }
        }
        id
    }

    fn inorder(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut stack = Vec::new();
        let mut cur = if self.nodes.is_empty() { None } else { Some(0) };
        while cur.is_some() || !stack.is_empty() {
            while let Some(i) = cur {
                stack.push(i);
                cur = self.nodes[i].left;
            }
            let i = stack.pop().unwrap();
            out.push(self.nodes[i].val);
            cur = self.nodes[i].right;
        }
        out
    }

    fn depth(&self, mut i: usize) -> usize {
        let mut d = 0;
        while let Some(p) = self.nodes[i].parent {
            d += 1; // walking up is a plain loop: no Weak pointers needed
            i = p;
        }
        d
    }

    /// Lowest common ancestor by walking both nodes up to the same depth.
    fn lca(&self, mut a: usize, mut b: usize) -> usize {
        let (mut da, mut db) = (self.depth(a), self.depth(b));
        while da > db {
            a = self.nodes[a].parent.unwrap();
            da -= 1;
        }
        while db > da {
            b = self.nodes[b].parent.unwrap();
            db -= 1;
        }
        while a != b {
            a = self.nodes[a].parent.unwrap();
            b = self.nodes[b].parent.unwrap();
        }
        a
    }
}

// ---- tries ----
#[derive(Default)]
struct ArrayTrieNode {
    children: [Option<Box<ArrayTrieNode>>; 26],
    end: bool,
}

#[derive(Default)]
struct ArrayTrie {
    root: ArrayTrieNode,
}

impl ArrayTrie {
    fn insert(&mut self, word: &str) {
        let mut node = &mut self.root;
        for b in word.bytes() {
            node = node.children[(b - b'a') as usize].get_or_insert_with(Default::default);
        }
        node.end = true;
    }
    fn contains(&self, word: &str) -> bool {
        let mut node = &self.root;
        for b in word.bytes() {
            match node.children[(b - b'a') as usize].as_deref() {
                Some(next) => node = next,
                None => return false,
            }
        }
        node.end
    }
}

#[derive(Default)]
struct MapTrieNode {
    children: HashMap<char, MapTrieNode>,
    end: bool,
}

impl MapTrieNode {
    fn insert(&mut self, word: &str) {
        let mut node = self;
        for ch in word.chars() {
            node = node.children.entry(ch).or_default();
        }
        node.end = true;
    }
    /// All stored words that start with `prefix`, sorted.
    fn with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut node = self;
        for ch in prefix.chars() {
            match node.children.get(&ch) {
                Some(next) => node = next,
                None => return Vec::new(),
            }
        }
        let mut out = Vec::new();
        let mut stack = vec![(node, prefix.to_string())];
        while let Some((n, word)) = stack.pop() {
            if n.end {
                out.push(word.clone());
            }
            for (&ch, child) in &n.children {
                let mut next = word.clone();
                next.push(ch);
                stack.push((child, next));
            }
        }
        out.sort();
        out
    }
}

fn main() {
    println!("== 1. LeetCode's TreeNode and a builder ==");
    let small = tree("1 2");
    println!("  {small:?}");
    let t = tree("3 9 20 null null 15 7");
    println!(
        "  built from the array, read back: {}",
        show(&to_level_order(&t))
    );
    let skew = tree("1 null 2 null 3");
    println!(
        "  a right-leaning chain:        {}",
        show(&to_level_order(&skew))
    );
    println!("  size of TreeNode = {} bytes", size_of::<TreeNode>());

    println!("\n== 2. recursive traversals ==");
    let t = tree("4 2 6 1 3 5 7");
    let (mut pre, mut ino, mut post) = (Vec::new(), Vec::new(), Vec::new());
    preorder(&t, &mut pre);
    inorder(&t, &mut ino);
    postorder(&t, &mut post);
    println!("  preorder  {pre:?}\n  inorder   {ino:?}\n  postorder {post:?}");
    println!("  max depth = {}", max_depth(&t));

    println!("\n== 3. iterative traversals and level order ==");
    println!("  preorder_iter  {:?}", preorder_iter(&t));
    println!("  inorder_iter   {:?}", inorder_iter(&t));
    println!("  postorder_iter {:?}", postorder_iter(&t));
    println!("  level_order    {:?}", level_order(&t));
    assert_eq!(pre, preorder_iter(&t));
    assert_eq!(ino, inorder_iter(&t));
    assert_eq!(post, postorder_iter(&t));

    println!("\n== 4. BST on the LeetCode node ==");
    let mut root: Link = None;
    for v in [5, 3, 8, 1, 4, 7, 9] {
        root = insert_into_bst(root, v);
    }
    println!(
        "  inserted 5 3 8 1 4 7 9 -> level order {}",
        show(&to_level_order(&root))
    );
    println!("  inorder (sorted!): {:?}", inorder_iter(&root));
    let hit = search_bst(&root, 4);
    println!("  search 4 -> subtree {}", show(&to_level_order(&hit)));
    println!(
        "  search 6 -> {:?}",
        search_bst(&root, 6).map(|n| n.borrow().val)
    );
    let bad = tree("5 4 6 null null 3 7");
    println!(
        "  [5,4,6,null,null,3,7]: parent-only check says {}, bounds check says {}",
        is_bst_wrong(&bad),
        is_bst(&bad, None, None)
    );
    println!("  the valid tree above: {}", is_bst(&root, None, None));

    println!("\n== 5. an owned tree with Box ==");
    let mut bst = BoxBst::default();
    let inserted: Vec<bool> = [50, 30, 70, 20, 40, 60, 80, 30]
        .iter()
        .map(|&v| bst.insert(v))
        .collect();
    println!("  insert results (the second 30 is a duplicate): {inserted:?}");
    println!(
        "  len = {}, height = {}, inorder = {:?}",
        bst.len,
        BoxBst::height(&bst.root),
        bst.inorder()
    );
    println!(
        "  contains 60: {}, contains 65: {}",
        bst.contains(60),
        bst.contains(65)
    );
    println!("  size of Node = {} bytes", size_of::<Node>());

    println!("\n== 6. an arena tree ==");
    let mut arena = ArenaBst::default();
    let ids: Vec<usize> = [5, 3, 8, 1, 4, 7, 9]
        .iter()
        .map(|&v| arena.insert(v))
        .collect();
    println!("  ids = {ids:?}");
    println!("  the node with id 4 = {:?}", arena.nodes[4]);
    println!("  inorder = {:?}", arena.inorder());
    println!(
        "  depth of key 4 = {}, depth of key 9 = {}",
        arena.depth(4),
        arena.depth(6)
    );
    let l = arena.lca(3, 4);
    println!(
        "  lowest common ancestor of keys 1 and 4 = key {}",
        arena.nodes[l].val
    );
    let l = arena.lca(3, 6);
    println!(
        "  lowest common ancestor of keys 1 and 9 = key {}",
        arena.nodes[l].val
    );
    println!("  size of ANode = {} bytes", size_of::<ANode>());

    println!("\n== 7. tries ==");
    let mut at = ArrayTrie::default();
    for w in ["car", "card", "care", "dog"] {
        at.insert(w);
    }
    println!(
        "  array trie: car {}, ca {}, card {}, cat {}",
        at.contains("car"),
        at.contains("ca"),
        at.contains("card"),
        at.contains("cat")
    );
    println!(
        "  size of one array-trie node = {} bytes",
        size_of::<ArrayTrieNode>()
    );
    let mut mt = MapTrieNode::default();
    for w in ["car", "card", "care", "cart", "dog", "naïve", "naïf"] {
        mt.insert(w);
    }
    println!("  map trie, prefix \"car\": {:?}", mt.with_prefix("car"));
    println!("  map trie, prefix \"na\": {:?}", mt.with_prefix("na"));
    println!("  map trie, prefix \"x\":  {:?}", mt.with_prefix("x"));

    println!("\n== 8. a very deep tree without recursion ==");
    let mut chain = ArenaBst::default();
    chain.nodes.push(ANode {
        val: 0,
        left: None,
        right: None,
        parent: None,
    });
    for i in 1..200_000usize {
        chain.nodes.push(ANode {
            val: i as i32,
            left: None,
            right: Some(i),
            parent: Some(i - 1),
        });
        chain.nodes[i - 1].right = Some(i);
    }
    println!(
        "  chain of {} nodes, depth of the last = {}",
        chain.nodes.len(),
        chain.depth(199_999)
    );
}
