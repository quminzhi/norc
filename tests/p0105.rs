// 105. Construct Binary Tree from Preorder and Inorder Traversal (Medium)
// https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/
//
// Reconstruct a binary tree from its preorder and inorder traversals and return its root. The
// input vectors describe the same nonempty tree of at most 3000 nodes. Every value is
// distinct. Inorder visits left subtree, node, right subtree. Preorder visits the node before
// its left and right subtrees.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0105.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(preorder: Vec<i32>, inorder: Vec<i32>, expected: Tree) {
    let actual = Solution::build_tree(preorder, inorder);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn two_nonempty_subtrees() {
    check(
        vec![3, 9, 20, 15, 7],
        vec![9, 3, 15, 20, 7],
        tree![3, 9, 20, null, null, 15, 7],
    );
    check(
        vec![0, -3, -2, 4, 2],
        vec![-3, -2, 0, 2, 4],
        tree![0, -3, 4, null, -2, 2],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn left_and_right_chains() {
    check(vec![1, 2, 3], vec![3, 2, 1], tree![1, 2, null, 3]);
    check(vec![1, 2, 3], vec![1, 2, 3], tree![1, null, 2, null, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn single_node() {
    check(vec![-1], vec![-1], tree![-1]);
}
