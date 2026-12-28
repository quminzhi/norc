// 226. Invert Binary Tree (Easy)
// https://leetcode.com/problems/invert-binary-tree/
//
// Return the mirror image of a binary tree by exchanging the left and right children of every
// node. The tree may contain repeated values or be empty.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0226.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, expected: Tree) {
    assert_eq!(levels(&Solution::invert_tree(root)), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0226")]
fn both_children() {
    check(tree![4, 2, 7, 1, 3, 6, 9], tree![4, 7, 2, 9, 6, 3, 1]);
    check(tree![2, 1, 3], tree![2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0226")]
fn empty_and_sparse() {
    check(tree![], tree![]);
    check(tree![0], tree![0]);
    check(tree![1, 2, null, null, 3], tree![1, null, 2, 3]);
    check(tree![1, 1, 1, 2], tree![1, 1, 1, null, null, null, 2]);
}
