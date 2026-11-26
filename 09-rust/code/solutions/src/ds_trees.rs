//! DS lesson 10 — Trees in Rust (reference solutions).

use std::cell::RefCell;
use std::collections::VecDeque;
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

/// Build a tree from LeetCode's level-order notation: `[Some(3), Some(9), Some(20), None, None, ...]`.
pub fn from_level_order(values: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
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

/// The inverse of `from_level_order`: level order with `None` for missing children, trailing `None`s trimmed.
pub fn to_level_order(root: &Option<Rc<RefCell<TreeNode>>>) -> Vec<Option<i32>> {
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

pub struct Solution;

impl Solution {
    /// LeetCode 94 — Binary Tree Inorder Traversal (iterative, explicit stack).
    pub fn inorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut out = Vec::new();
        let mut stack: Vec<Rc<RefCell<TreeNode>>> = Vec::new();
        let mut cur = root;
        while cur.is_some() || !stack.is_empty() {
            while let Some(node) = cur {
                cur = node.borrow().left.clone(); // walk left as far as possible ...
                stack.push(node); // ... remembering the way back
            }
            let node = stack.pop().unwrap();
            out.push(node.borrow().val); // visit
            cur = node.borrow().right.clone(); // then the right subtree
        }
        out
    }

    /// LeetCode 102 — Binary Tree Level Order Traversal (BFS with a queue, one level per round).
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut levels = Vec::new();
        let mut queue = VecDeque::new();
        if let Some(node) = root {
            queue.push_back(node);
        }
        while !queue.is_empty() {
            let mut level = Vec::new();
            for _ in 0..queue.len() {
                // `len()` is read once: it is this level's width
                let node = queue.pop_front().unwrap();
                level.push(node.borrow().val);
                if let Some(left) = node.borrow().left.clone() {
                    queue.push_back(left);
                }
                if let Some(right) = node.borrow().right.clone() {
                    queue.push_back(right);
                }
            }
            levels.push(level);
        }
        levels
    }

    /// LeetCode 104 — Maximum Depth of Binary Tree (recursive).
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        match root {
            None => 0,
            Some(node) => {
                let node = node.borrow();
                1 + Self::max_depth(node.left.clone()).max(Self::max_depth(node.right.clone()))
            }
        }
    }

    /// LeetCode 98 — Validate Binary Search Tree: every node must lie strictly between the bounds
    /// inherited from its ancestors (comparing with the parent alone is the classic bug).
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        Self::within(&root, None, None)
    }

    fn within(node: &Option<Rc<RefCell<TreeNode>>>, low: Option<i32>, high: Option<i32>) -> bool {
        match node {
            None => true,
            Some(rc) => {
                let n = rc.borrow();
                low.is_none_or(|lo| n.val > lo)
                    && high.is_none_or(|hi| n.val < hi)
                    && Self::within(&n.left, low, Some(n.val))
                    && Self::within(&n.right, Some(n.val), high)
            }
        }
    }

    /// LeetCode 230 — Kth Smallest Element in a BST (iterative inorder, stop after k visits).
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        let mut remaining = k;
        let mut stack: Vec<Rc<RefCell<TreeNode>>> = Vec::new();
        let mut cur = root;
        loop {
            while let Some(node) = cur {
                cur = node.borrow().left.clone();
                stack.push(node);
            }
            let node = stack.pop().expect("k is at most the number of nodes");
            remaining -= 1;
            if remaining == 0 {
                return node.borrow().val;
            }
            cur = node.borrow().right.clone();
        }
    }
}

/// One trie node: 26 optional children (one per lowercase letter) and an end-of-word flag.
#[derive(Default)]
struct TrieNode {
    children: [Option<Box<TrieNode>>; 26],
    end: bool,
}

/// LeetCode 208 — Implement Trie (Prefix Tree), lowercase words only.
#[derive(Default)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Trie::default()
    }

    pub fn insert(&mut self, word: String) {
        let mut node = &mut self.root;
        for b in word.bytes() {
            // `get_or_insert_with` makes the child if it is missing and hands back `&mut Box<TrieNode>`
            node = node.children[(b - b'a') as usize].get_or_insert_with(Default::default);
        }
        node.end = true;
    }

    pub fn search(&self, word: String) -> bool {
        self.walk(&word).is_some_and(|node| node.end)
    }

    pub fn starts_with(&self, prefix: String) -> bool {
        self.walk(&prefix).is_some()
    }

    /// Follow `s` from the root; `None` when some letter has no child.
    fn walk(&self, s: &str) -> Option<&TrieNode> {
        let mut node = &self.root;
        for b in s.bytes() {
            node = node.children[(b - b'a') as usize].as_deref()?;
        }
        Some(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(values: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
        from_level_order(values)
    }

    fn lc(values: &[i32]) -> Option<Rc<RefCell<TreeNode>>> {
        // 0 stands for "null" in these small tests (no real node has value 0 here)
        let v: Vec<Option<i32>> = values
            .iter()
            .map(|&x| if x == 0 { None } else { Some(x) })
            .collect();
        t(&v)
    }

    #[test]
    fn builder_round_trip() {
        let a = [Some(3), Some(9), Some(20), None, None, Some(15), Some(7)];
        assert_eq!(to_level_order(&from_level_order(&a)), a.to_vec());
        assert_eq!(from_level_order(&[]), None);
        assert_eq!(to_level_order(&None), Vec::<Option<i32>>::new());
        let skew = [Some(1), None, Some(2), None, Some(3)];
        assert_eq!(to_level_order(&from_level_order(&skew)), skew.to_vec());
    }

    #[test]
    fn inorder_traversal_cases() {
        assert_eq!(
            Solution::inorder_traversal(lc(&[1, 0, 2, 3])),
            vec![1, 3, 2]
        );
        assert_eq!(Solution::inorder_traversal(None), Vec::<i32>::new());
        assert_eq!(Solution::inorder_traversal(lc(&[1])), vec![1]);
        assert_eq!(
            Solution::inorder_traversal(lc(&[4, 2, 6, 1, 3, 5, 7])),
            vec![1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn level_order_cases() {
        assert_eq!(
            Solution::level_order(lc(&[3, 9, 20, 0, 0, 15, 7])),
            vec![vec![3], vec![9, 20], vec![15, 7]]
        );
        assert_eq!(Solution::level_order(lc(&[1])), vec![vec![1]]);
        assert_eq!(Solution::level_order(None), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn max_depth_cases() {
        assert_eq!(Solution::max_depth(lc(&[3, 9, 20, 0, 0, 15, 7])), 3);
        assert_eq!(Solution::max_depth(lc(&[1, 0, 2])), 2);
        assert_eq!(Solution::max_depth(None), 0);
    }

    #[test]
    fn is_valid_bst_cases() {
        assert!(Solution::is_valid_bst(lc(&[2, 1, 3])));
        assert!(!Solution::is_valid_bst(lc(&[5, 1, 4, 0, 0, 3, 6])));
        // 3 sits in the right subtree of 5 but is smaller than 5: only the bounds catch it
        assert!(!Solution::is_valid_bst(lc(&[5, 4, 6, 0, 0, 3, 7])));
        assert!(!Solution::is_valid_bst(lc(&[2, 2, 2])));
        assert!(Solution::is_valid_bst(None));
        assert!(Solution::is_valid_bst(t(&[Some(i32::MIN)])));
        assert!(Solution::is_valid_bst(t(&[
            Some(i32::MAX),
            Some(i32::MAX - 1)
        ])));
    }

    #[test]
    fn kth_smallest_cases() {
        assert_eq!(Solution::kth_smallest(lc(&[3, 1, 4, 0, 2]), 1), 1);
        assert_eq!(Solution::kth_smallest(lc(&[5, 3, 6, 2, 4, 0, 0, 1]), 3), 3);
        assert_eq!(Solution::kth_smallest(lc(&[5, 3, 6, 2, 4, 0, 0, 1]), 6), 6);
    }

    #[test]
    fn trie_cases() {
        let mut trie = Trie::new();
        trie.insert("apple".to_string());
        assert!(trie.search("apple".to_string()));
        assert!(!trie.search("app".to_string()));
        assert!(trie.starts_with("app".to_string()));
        trie.insert("app".to_string());
        assert!(trie.search("app".to_string()));
        assert!(!trie.starts_with("b".to_string()));
        assert!(!trie.search("apples".to_string()));
        assert!(trie.starts_with(String::new()));
    }
}
