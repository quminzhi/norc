// 333. Largest BST Subtree (Medium)
// https://leetcode.com/problems/largest-bst-subtree/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Find the maximum number of nodes in a subtree that is a strict binary search tree. A
// subtree must include all descendants of its root. Every key in the left subtree must be
// smaller and every key in the right subtree greater. Return zero for an empty tree.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn largest_bst_subtree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0333.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn valid_subtrees() {
    assert_eq!(Solution::largest_bst_subtree(tree![]), 0);
    assert_eq!(Solution::largest_bst_subtree(tree![1]), 1);
    assert_eq!(Solution::largest_bst_subtree(tree![2, 1, 3]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn strict_bounds_in_both_branches() {
    assert_eq!(
        Solution::largest_bst_subtree(tree![10, 5, 15, 1, 8, null, 7]),
        3
    );
    assert_eq!(Solution::largest_bst_subtree(tree![5, 3, 7, 1, 6]), 3);
    assert_eq!(Solution::largest_bst_subtree(tree![1, 1, 1]), 1);
    assert_eq!(Solution::largest_bst_subtree(tree![4, 2, 8, 3, 1, 6, 9]), 3);
}
