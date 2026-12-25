//! DSA lesson 12 — Binary search trees (exercises).
//!
//! The lesson is `08-dsa/12_binary_search_trees.ipynb`; its "In Rust" section explains them.
//! Replace every `todo!()`; the solved versions are in `solutions/src/` under the same file name.
//! `from_level_order` and `to_level_order` are ready-made helpers, not exercises.
//! Run the tests with `cargo test -p exercises dsa_12` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cell::RefCell;
#[allow(unused_imports)] // `BTreeSet` is for `contains_nearby_almost_duplicate`
use std::collections::BTreeSet;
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
    /// LeetCode 701 — Insert into a Binary Search Tree: walk down to the empty slot.
    pub fn insert_into_bst(
        root: Option<Rc<RefCell<TreeNode>>>,
        val: i32,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!(
            "empty tree → the new node; else loop: pick &mut left/right by comparing, step into Some(child), fill None and return root"
        )
    }

    /// LeetCode 98 — Validate Binary Search Tree: every value must lie inside the bounds from above.
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!(
            "inner fn ok(node, lo: i64, hi: i64): lo < v < hi, left gets (lo, v), right gets (v, hi)"
        )
    }

    /// LeetCode 230 — Kth Smallest Element in a BST: iterative inorder, stop at the k-th visit.
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        todo!(
            "Vec stack: push the left spine, pop, count down k, then continue from the popped node's right child"
        )
    }

    /// LeetCode 235 — Lowest Common Ancestor of a BST: walk down until p and q split.
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!(
            "read p and q's values; go left while both are smaller, right while both are larger; otherwise this node is the answer"
        )
    }

    /// LeetCode 220 — Contains Duplicate III: a sorted window of the last `index_diff` values.
    pub fn contains_nearby_almost_duplicate(
        nums: Vec<i32>,
        index_diff: i32,
        value_diff: i32,
    ) -> bool {
        todo!(
            "BTreeSet<i64> of the last k values; window.range(x - t..=x + t).next() finds a close value in O(log k)"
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
        let v = node.borrow().val;
        if v == val {
            return Some(Rc::clone(node));
        }
        let b = node.borrow();
        if val < v {
            find(&b.left, val)
        } else {
            find(&b.right, val)
        }
    }

    #[test]
    fn insert_into_bst_cases() {
        let t = Solution::insert_into_bst(tree("[4,2,7,1,3]"), 5);
        assert_eq!(to_level_order(&t), to_level_order(&tree("[4,2,7,1,3,5]")));
        let t = Solution::insert_into_bst(tree("[40,20,60,10,30,50,70]"), 25);
        assert_eq!(
            to_level_order(&t),
            to_level_order(&tree("[40,20,60,10,30,50,70,null,null,25]"))
        );
        assert_eq!(
            to_level_order(&Solution::insert_into_bst(None, 5)),
            vec![Some(5)]
        );
    }

    #[test]
    fn is_valid_bst_cases() {
        assert!(Solution::is_valid_bst(tree("[2,1,3]")));
        assert!(!Solution::is_valid_bst(tree("[5,1,4,null,null,3,6]")));
        assert!(!Solution::is_valid_bst(tree("[5,4,6,null,null,3,7]"))); // 3 is below 5's right side
        assert!(!Solution::is_valid_bst(tree("[2,2,2]"))); // duplicates are not allowed
        assert!(Solution::is_valid_bst(tree("[2147483647]")));
        assert!(Solution::is_valid_bst(tree(
            "[-2147483648,null,2147483647]"
        )));
    }

    #[test]
    fn kth_smallest_cases() {
        assert_eq!(Solution::kth_smallest(tree("[3,1,4,null,2]"), 1), 1);
        assert_eq!(
            Solution::kth_smallest(tree("[5,3,6,2,4,null,null,1]"), 3),
            3
        );
        assert_eq!(
            Solution::kth_smallest(tree("[8,3,10,1,6,null,14,null,null,4,7,13]"), 9),
            14
        );
    }

    #[test]
    fn lowest_common_ancestor_cases() {
        let t = tree("[6,2,8,0,4,7,9,null,null,3,5]");
        let lca = |p: i32, q: i32| {
            Solution::lowest_common_ancestor(t.clone(), find(&t, p), find(&t, q))
                .map(|n| n.borrow().val)
        };
        assert_eq!(lca(2, 8), Some(6));
        assert_eq!(lca(2, 4), Some(2));
        assert_eq!(lca(3, 5), Some(4));
        assert_eq!(lca(9, 7), Some(8));
    }

    #[test]
    fn contains_nearby_almost_duplicate_cases() {
        assert!(Solution::contains_nearby_almost_duplicate(
            vec![1, 2, 3, 1],
            3,
            0
        ));
        assert!(!Solution::contains_nearby_almost_duplicate(
            vec![1, 5, 9, 1, 5, 9],
            2,
            3
        ));
        assert!(Solution::contains_nearby_almost_duplicate(
            vec![1, 3, 6, 2],
            1,
            2
        ));
        assert!(!Solution::contains_nearby_almost_duplicate(
            vec![-2147483648, 2147483647],
            1,
            1
        ));
        assert!(!Solution::contains_nearby_almost_duplicate(
            vec![1, 2],
            0,
            5
        )); // index_diff 0: no pair
    }
}
