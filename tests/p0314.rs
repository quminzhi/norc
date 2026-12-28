// 314. Binary Tree Vertical Order Traversal (Medium)
// https://leetcode.com/problems/binary-tree-vertical-order-traversal/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// List the nodes of a binary tree by column, from left to right. The root is in column zero.
// Left and right edges move one column left and right respectively. Within a column use
// top-to-bottom order, breaking ties by left-to-right position, not value. Return an empty
// vector for an empty tree.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn vertical_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0314.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0314")]
fn columns_and_equal_rows() {
    assert_eq!(
        Solution::vertical_order(tree![3, 9, 20, null, null, 15, 7]),
        vec![vec![9], vec![3, 15], vec![20], vec![7]]
    );
    assert_eq!(
        Solution::vertical_order(tree![1, 2, 3, 4, 9, 6, 7]),
        vec![vec![4], vec![2], vec![1, 9, 6], vec![3], vec![7]]
    );
    assert_eq!(
        Solution::vertical_order(tree![5, 5, 5, null, 5, 5]),
        vec![vec![5], vec![5, 5, 5], vec![5]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0314")]
fn small_and_skewed() {
    assert_eq!(Solution::vertical_order(None), Vec::<Vec<i32>>::new());
    assert_eq!(Solution::vertical_order(tree![8]), vec![vec![8]]);
    assert_eq!(
        Solution::vertical_order(tree![3, 2, null, 1]),
        vec![vec![1], vec![2], vec![3]]
    );
}
