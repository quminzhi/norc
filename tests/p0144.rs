// 144. Binary Tree Preorder Traversal (Easy)
// https://leetcode.com/problems/binary-tree-preorder-traversal/
//
// Return the preorder sequence of values of a binary tree. At every nonempty node use the
// order node, left subtree, right subtree. Include every node exactly once even when values
// repeat. An empty tree has an empty sequence.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn preorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0144.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn missing_children() {
    assert_eq!(
        Solution::preorder_traversal(tree![1, null, 2, 3]),
        vec![1, 2, 3]
    );
    assert_eq!(
        Solution::preorder_traversal(tree![3, 9, 20, null, null, 15, 7]),
        vec![3, 9, 20, 15, 7]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn repeated_and_negative_values() {
    assert_eq!(
        Solution::preorder_traversal(tree![5, -2, 0, null, 5]),
        vec![5, -2, 5, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn empty_and_singleton() {
    assert_eq!(Solution::preorder_traversal(None), Vec::<i32>::new());
    assert_eq!(Solution::preorder_traversal(tree![8]), vec![8]);
}
