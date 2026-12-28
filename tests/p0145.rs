// 145. Binary Tree Postorder Traversal (Easy)
// https://leetcode.com/problems/binary-tree-postorder-traversal/
//
// Return the postorder sequence of values of a binary tree. At every nonempty node use the
// order left subtree, right subtree, node. Include every node exactly once even when values
// repeat. An empty tree has an empty sequence.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn postorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0145.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn missing_children() {
    assert_eq!(
        Solution::postorder_traversal(tree![1, null, 2, 3]),
        vec![3, 2, 1]
    );
    assert_eq!(
        Solution::postorder_traversal(tree![3, 9, 20, null, null, 15, 7]),
        vec![9, 15, 7, 20, 3]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn repeated_and_negative_values() {
    assert_eq!(
        Solution::postorder_traversal(tree![5, -2, 0, null, 5]),
        vec![5, -2, 0, 5]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn empty_and_singleton() {
    assert_eq!(Solution::postorder_traversal(None), Vec::<i32>::new());
    assert_eq!(Solution::postorder_traversal(tree![8]), vec![8]);
}
