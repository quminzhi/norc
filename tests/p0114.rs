// 114. Flatten Binary Tree to Linked List (Medium)
// https://leetcode.com/problems/flatten-binary-tree-to-linked-list/
//
// Reshape the given binary tree into one chain using its right child links. Follow the
// original preorder (node, left subtree, right subtree). Every left link and the final right
// link must be empty. Modify the root passed by mutable reference. The input can be empty.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn flatten(root: &mut Option<Rc<RefCell<TreeNode>>>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0114.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(mut root: Tree, expected: &[i32]) {
    Solution::flatten(&mut root);
    let mut cursor = root;
    for &v in expected {
        let node = cursor.expect("chain ended early");
        let node = node.borrow();
        assert_eq!(node.val, v);
        assert!(node.left.is_none(), "unexpected left child at {v}");
        cursor = node.right.clone();
    }
    assert!(cursor.is_none(), "extra node or cycle");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn joins_left_tail_to_right_subtree() {
    check(tree![1, 2, 5, 3, 4, null, 6], &[1, 2, 3, 4, 5, 6]);
    check(tree![1, 2, 3, null, 4, 5], &[1, 2, 4, 3, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn one_sided_and_repeated_values() {
    check(tree![3, 2, null, 1], &[3, 2, 1]);
    check(tree![1, null, 2, null, 2], &[1, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn empty_and_singleton() {
    check(None, &[]);
    check(tree![0], &[0]);
}
