// 110. Balanced Binary Tree (Easy)
// https://leetcode.com/problems/balanced-binary-tree/
//
// Determine whether a binary tree is height-balanced. At every node, the heights of its left
// and right subtrees must differ by at most one. The empty tree is balanced.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0110.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn shallow_trees() {
    assert!(Solution::is_balanced(None));
    assert!(Solution::is_balanced(tree![1]));
    assert!(Solution::is_balanced(tree![1, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn balanced_and_unbalanced_roots() {
    assert!(Solution::is_balanced(tree![3, 9, 20, null, null, 15, 7]));
    assert!(!Solution::is_balanced(tree![1, null, 2, null, 3]));
    assert!(!Solution::is_balanced(tree![
        1, 2, 2, 3, 3, null, null, 4, 4
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn imbalance_below_a_balanced_root() {
    assert!(!Solution::is_balanced(tree![
        1, 2, 3, 4, null, null, 5, 6, null, null, 7
    ]));
}
