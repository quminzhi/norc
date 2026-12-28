// 106. Construct Binary Tree from Inorder and Postorder Traversal (Medium)
// https://leetcode.com/problems/construct-binary-tree-from-inorder-and-postorder-traversal/
//
// Reconstruct a binary tree from its inorder and postorder traversals and return its root.
// The input vectors describe the same nonempty tree of at most 3000 nodes. Every value is
// distinct. Inorder visits left subtree, node, right subtree. Postorder visits the left and
// right subtrees before the node.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn build_tree(inorder: Vec<i32>, postorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0106.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(inorder: Vec<i32>, postorder: Vec<i32>, expected: Tree) {
    let actual = Solution::build_tree(inorder, postorder);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0106")]
fn two_nonempty_subtrees() {
    check(
        vec![9, 3, 15, 20, 7],
        vec![9, 15, 7, 20, 3],
        tree![3, 9, 20, null, null, 15, 7],
    );
    check(
        vec![-3, -2, 0, 2, 4],
        vec![-2, -3, 2, 4, 0],
        tree![0, -3, 4, null, -2, 2],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0106")]
fn left_and_right_chains() {
    check(vec![3, 2, 1], vec![3, 2, 1], tree![1, 2, null, 3]);
    check(vec![1, 2, 3], vec![3, 2, 1], tree![1, null, 2, null, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0106")]
fn single_node() {
    check(vec![-1], vec![-1], tree![-1]);
}
