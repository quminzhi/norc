// 199. Binary Tree Right Side View (Medium)
// https://leetcode.com/problems/binary-tree-right-side-view/
//
// View a binary tree from its right side. Return the single rightmost value at each depth,
// starting at the root. A deeper level may be visible through the left subtree even if the
// right subtree ends earlier. Skip missing children. Return an empty vector for an empty
// tree.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn right_side_view(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0199.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn sparse_levels() {
    assert_eq!(
        Solution::right_side_view(tree![3, 9, 20, null, null, 15, 7]),
        vec![3, 20, 7]
    );
    assert_eq!(
        Solution::right_side_view(tree![1, 2, 3, null, 5, null, 4, 6]),
        vec![1, 3, 4, 6]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn four_levels_and_duplicate_values() {
    assert_eq!(
        Solution::right_side_view(tree![1, 2, 3, 4, null, 5, 6, 7, 8, null, 9]),
        vec![1, 3, 6, 9]
    );
    assert_eq!(Solution::right_side_view(tree![0, -1, -1]), vec![0, -1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn empty_and_singleton() {
    assert_eq!(Solution::right_side_view(None), Vec::<i32>::new());
    assert_eq!(Solution::right_side_view(tree![4]), vec![4]);
}
