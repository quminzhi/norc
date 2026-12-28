// 100. Same Tree (Easy)
// https://leetcode.com/problems/same-tree/
//
// Return true exactly when the two binary trees have the same shape and equal values at every
// corresponding position. Both trees may be empty. Left and right child positions are
// distinct.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0100.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn empty_comparisons() {
    assert!(Solution::is_same_tree(None, None));
    assert!(!Solution::is_same_tree(None, tree![1]));
    assert!(!Solution::is_same_tree(tree![1], None));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn matching_shape() {
    assert!(Solution::is_same_tree(tree![1, 2, 3], tree![1, 2, 3]));
    assert!(!Solution::is_same_tree(tree![1, 2, 1], tree![1, 1, 2]));
    assert!(!Solution::is_same_tree(
        tree![0, -1, 2, null, 3],
        tree![0, -1, 2, null, 4]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn same_values_different_positions() {
    assert!(!Solution::is_same_tree(tree![1, 2], tree![1, null, 2]));
    assert!(!Solution::is_same_tree(
        tree![1, 1, 1, 1],
        tree![1, 1, 1, null, 1]
    ));
}
