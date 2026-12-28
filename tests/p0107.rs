// 107. Binary Tree Level Order Traversal II (Medium)
// https://leetcode.com/problems/binary-tree-level-order-traversal-ii/
//
// For a binary tree, group the node values by depth. Start with the deepest level and finish
// at the root. Keep the nodes of each level in left-to-right order. Skip missing children.
// Return an empty vector for an empty tree.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn level_order_bottom(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0107.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0107")]
fn sparse_levels() {
    assert_eq!(
        Solution::level_order_bottom(tree![3, 9, 20, null, null, 15, 7]),
        vec![vec![15, 7], vec![9, 20], vec![3]]
    );
    assert_eq!(
        Solution::level_order_bottom(tree![1, 2, 3, null, 5, null, 4, 6]),
        vec![vec![6], vec![5, 4], vec![2, 3], vec![1]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0107")]
fn four_levels_and_duplicate_values() {
    assert_eq!(
        Solution::level_order_bottom(tree![1, 2, 3, 4, null, 5, 6, 7, 8, null, 9]),
        vec![vec![7, 8, 9], vec![4, 5, 6], vec![2, 3], vec![1]]
    );
    assert_eq!(
        Solution::level_order_bottom(tree![0, -1, -1]),
        vec![vec![-1, -1], vec![0]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0107")]
fn empty_and_singleton() {
    assert_eq!(Solution::level_order_bottom(None), Vec::<Vec<i32>>::new());
    assert_eq!(Solution::level_order_bottom(tree![4]), vec![vec![4]]);
}
