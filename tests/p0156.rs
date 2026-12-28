// 156. Binary Tree Upside Down (Medium)
// https://leetcode.com/problems/binary-tree-upside-down/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Flip a binary tree so that the original leftmost node becomes the new root. For each
// original parent and its left child, make the parent the child's right child and the
// original right sibling the child's left child. The original root becomes a leaf. Each right
// child, if present, is a leaf with a left sibling. Empty and single-node trees are
// unchanged.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn upside_down_binary_tree(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0156.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, expected: Tree) {
    let actual = Solution::upside_down_binary_tree(root);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn flip_several_levels() {
    check(tree![1, 2, 3, 4, 5], tree![4, 5, 2, null, null, 3, 1]);
    check(tree![1, 2, 3], tree![2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn optional_right_siblings() {
    check(tree![1, 2, null, 3], tree![3, null, 2, null, 1]);
    check(tree![1, 2, 3, 4], tree![4, null, 2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn no_edges() {
    check(None, None);
    check(tree![1], tree![1]);
}
