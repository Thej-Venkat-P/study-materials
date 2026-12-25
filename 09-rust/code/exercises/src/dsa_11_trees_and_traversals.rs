//! DSA lesson 11 — Trees and traversals (exercises).
//!
//! The lesson is `08-dsa/11_trees_and_traversals.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! `from_level_order` and `to_level_order` are ready-made helpers, not exercises.
//! Run the tests with `cargo test -p exercises dsa_11` (from `09-rust/code`).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

pub struct Solution;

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

/// Build a tree from LeetCode's level order (`None` = no node), e.g. `[3, 9, 20, null, null, 15, 7]`.
pub fn from_level_order(values: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
    let first = (*values.first()?)?;
    let root = Rc::new(RefCell::new(TreeNode::new(first)));
    let mut queue = VecDeque::from([Rc::clone(&root)]);
    let mut items = values[1..].iter();
    while let Some(node) = queue.pop_front() {
        for is_left in [true, false] {
            match items.next() {
                None => return Some(root),
                Some(None) => {}
                Some(&Some(v)) => {
                    let child = Rc::new(RefCell::new(TreeNode::new(v)));
                    queue.push_back(Rc::clone(&child));
                    if is_left {
                        node.borrow_mut().left = Some(child);
                    } else {
                        node.borrow_mut().right = Some(child);
                    }
                }
            }
        }
    }
    Some(root)
}

/// Read a tree back into LeetCode's level order (trailing `None`s removed).
pub fn to_level_order(root: &Option<Rc<RefCell<TreeNode>>>) -> Vec<Option<i32>> {
    let mut out = Vec::new();
    let mut queue = VecDeque::from([root.clone()]);
    while let Some(slot) = queue.pop_front() {
        match slot {
            None => out.push(None),
            Some(node) => {
                let node = node.borrow();
                out.push(Some(node.val));
                queue.push_back(node.left.clone());
                queue.push_back(node.right.clone());
            }
        }
    }
    while out.last() == Some(&None) {
        out.pop();
    }
    out
}

impl Solution {
    /// LeetCode 104 — Maximum Depth of Binary Tree: 1 + the deeper child's depth.
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!(
            "match root: None => 0; Some(node) => borrow() it and recurse on node.left.clone() and node.right.clone()"
        )
    }

    /// LeetCode 226 — Invert Binary Tree: swap the children of every node.
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!(
            "borrow_mut() the node, take() both children, store the inverted right child on the left and vice versa; return root"
        )
    }

    /// LeetCode 102 — Binary Tree Level Order Traversal: BFS, one level per round.
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!(
            "VecDeque of Rc nodes; each round pops exactly queue.len() nodes and pushes their children (queue.extend(node.left.clone()))"
        )
    }

    /// LeetCode 543 — Diameter of Binary Tree: the longest path (in edges) bends at some node.
    pub fn diameter_of_binary_tree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!(
            "inner fn height(&Option<..>, best: &mut i32) -> i32: update best with lh + rh, return 1 + max(lh, rh)"
        )
    }

    /// LeetCode 236 — Lowest Common Ancestor of a Binary Tree (nodes compared by identity).
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!(
            "return the node if Rc::ptr_eq with p or q; recurse left and right; both Some => this node, else whichever is Some"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "[3,9,20,null,null,15,7]" → a tree, like LeetCode's test input.
    fn tree(s: &str) -> Option<Rc<RefCell<TreeNode>>> {
        let inner = s.trim_matches(|c| c == '[' || c == ']');
        let values: Vec<Option<i32>> = inner
            .split(',')
            .filter(|t| !t.is_empty())
            .map(|t| t.trim().parse().ok())
            .collect();
        from_level_order(&values)
    }

    fn find(root: &Option<Rc<RefCell<TreeNode>>>, val: i32) -> Option<Rc<RefCell<TreeNode>>> {
        let node = root.as_ref()?;
        if node.borrow().val == val {
            return Some(Rc::clone(node));
        }
        let b = node.borrow();
        find(&b.left, val).or_else(|| find(&b.right, val))
    }

    #[test]
    fn helpers_round_trip() {
        let t = tree("[3,9,20,null,null,15,7]");
        assert_eq!(
            to_level_order(&t),
            vec![Some(3), Some(9), Some(20), None, None, Some(15), Some(7)]
        );
        assert_eq!(to_level_order(&tree("[]")), vec![]);
        assert_eq!(
            to_level_order(&tree("[1,null,2]")),
            vec![Some(1), None, Some(2)]
        );
    }

    #[test]
    fn max_depth_cases() {
        assert_eq!(Solution::max_depth(tree("[3,9,20,null,null,15,7]")), 3);
        assert_eq!(Solution::max_depth(tree("[1,null,2]")), 2);
        assert_eq!(Solution::max_depth(tree("[]")), 0);
    }

    #[test]
    fn invert_tree_cases() {
        let inverted = Solution::invert_tree(tree("[4,2,7,1,3,6,9]"));
        assert_eq!(
            to_level_order(&inverted),
            to_level_order(&tree("[4,7,2,9,6,3,1]"))
        );
        let inverted = Solution::invert_tree(tree("[2,1]"));
        assert_eq!(to_level_order(&inverted), vec![Some(2), None, Some(1)]);
        assert_eq!(Solution::invert_tree(None), None);
    }

    #[test]
    fn level_order_cases() {
        assert_eq!(
            Solution::level_order(tree("[3,9,20,null,null,15,7]")),
            vec![vec![3], vec![9, 20], vec![15, 7]]
        );
        assert_eq!(Solution::level_order(tree("[1]")), vec![vec![1]]);
        assert!(Solution::level_order(tree("[]")).is_empty());
    }

    #[test]
    fn diameter_cases() {
        assert_eq!(Solution::diameter_of_binary_tree(tree("[1,2,3,4,5]")), 3);
        assert_eq!(Solution::diameter_of_binary_tree(tree("[1,2]")), 1);
        assert_eq!(Solution::diameter_of_binary_tree(tree("[1]")), 0);
        // the longest path (8-6-4-2-5-7-9) does not pass through the root
        let t = tree("[1,2,3,4,5,null,null,6,null,null,7,8,null,null,9]");
        assert_eq!(Solution::diameter_of_binary_tree(t), 6);
    }

    #[test]
    fn lowest_common_ancestor_cases() {
        let t = tree("[3,5,1,6,2,0,8,null,null,7,4]");
        let lca = |p: i32, q: i32| {
            Solution::lowest_common_ancestor(t.clone(), find(&t, p), find(&t, q))
                .map(|n| n.borrow().val)
        };
        assert_eq!(lca(5, 1), Some(3));
        assert_eq!(lca(5, 4), Some(5)); // a node is its own ancestor
        assert_eq!(lca(7, 8), Some(3));
        assert_eq!(lca(6, 4), Some(5));
        let t2 = tree("[1,2]");
        let got = Solution::lowest_common_ancestor(t2.clone(), find(&t2, 1), find(&t2, 2));
        assert_eq!(got.map(|n| n.borrow().val), Some(1));
    }
}
