//! DSA lesson 12 — Binary search trees (reference solutions).
//!
//! The lesson is `08-dsa/12_binary_search_trees.ipynb`; its "In Rust" section shows these functions.
//! Run the tests with `cargo test -p solutions dsa_12` (from `09-rust/code`).

#![allow(clippy::ptr_arg)] // LeetCode hands us owned `Vec`s; we keep its exact signatures

use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};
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
        let new = Some(Rc::new(RefCell::new(TreeNode::new(val))));
        let Some(mut node) = root.clone() else {
            return new;
        };
        loop {
            let next = {
                let mut n = node.borrow_mut();
                let slot = if val < n.val {
                    &mut n.left
                } else {
                    &mut n.right
                };
                match slot {
                    Some(child) => Rc::clone(child),
                    None => {
                        *slot = new; // found the empty place: attach the new leaf
                        return root;
                    }
                }
            }; // the borrow of `node` ends here, before `node` is replaced
            node = next;
        }
    }

    /// LeetCode 98 — Validate Binary Search Tree: every value must lie inside the bounds from above.
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn ok(node: &Option<Rc<RefCell<TreeNode>>>, lo: i64, hi: i64) -> bool {
            let Some(n) = node else { return true };
            let n = n.borrow();
            let v = n.val as i64; // i64 bounds: a node may hold i32::MIN or i32::MAX itself
            lo < v && v < hi && ok(&n.left, lo, v) && ok(&n.right, v, hi)
        }
        ok(&root, i64::MIN, i64::MAX)
    }

    /// LeetCode 230 — Kth Smallest Element in a BST: iterative inorder, stop at the k-th visit.
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        let (mut stack, mut node, mut k) = (Vec::new(), root, k);
        loop {
            while let Some(n) = node {
                node = n.borrow().left.clone(); // walk down the left spine
                stack.push(n);
            }
            let n = stack.pop().expect("k is at most the number of nodes");
            k -= 1;
            if k == 0 {
                return n.borrow().val;
            }
            node = n.borrow().right.clone();
        }
    }

    /// LeetCode 235 — Lowest Common Ancestor of a BST: walk down until p and q split.
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let (pv, qv) = (p?.borrow().val, q?.borrow().val);
        let (lo, hi) = (pv.min(qv), pv.max(qv));
        let mut node = root;
        while let Some(n) = node {
            let v = n.borrow().val;
            node = if hi < v {
                n.borrow().left.clone() // both smaller: the split is on the left
            } else if lo > v {
                n.borrow().right.clone() // both larger: on the right
            } else {
                return Some(n); // p and q on different sides (or n is one of them)
            };
        }
        None
    }

    /// LeetCode 220 — Contains Duplicate III: a sorted window of the last `index_diff` values.
    pub fn contains_nearby_almost_duplicate(
        nums: Vec<i32>,
        index_diff: i32,
        value_diff: i32,
    ) -> bool {
        let (k, t) = (index_diff as usize, value_diff as i64);
        let mut window = BTreeSet::new(); // i64: x - t and x + t must not overflow
        for (i, &x) in nums.iter().enumerate() {
            let x = x as i64;
            if window.range(x - t..=x + t).next().is_some() {
                return true; // some value in the window lies within t of x
            }
            window.insert(x);
            if i >= k {
                window.remove(&(nums[i - k] as i64)); // keep only the last k values
            }
        }
        false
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
