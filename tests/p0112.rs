// 112. Path Sum (Easy)
// https://leetcode.com/problems/path-sum/
//
// Return true if at least one path from the root to a leaf has a sum of node values equal to
// target_sum. A leaf has no children. Negative values are allowed. An empty tree has no
// qualifying path, even for target zero.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn has_path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0112.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0112")]
fn root_to_leaf_paths() {
    assert!(Solution::has_path_sum(
        tree![5, 4, 8, 11, null, 13, 4, 7, 2, null, null, 5, 1],
        22
    ));
    assert!(!Solution::has_path_sum(tree![1, 2, 3], 5));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0112")]
fn empty_tree_and_non_leaf_prefix() {
    assert!(!Solution::has_path_sum(None, 0));
    assert!(!Solution::has_path_sum(tree![1, 2], 1));
    assert!(Solution::has_path_sum(tree![0], 0));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0112")]
fn negatives_and_equal_paths() {
    assert!(Solution::has_path_sum(tree![-2, null, -3], -5));
    assert!(Solution::has_path_sum(tree![1, -1, -1], 0));
}
