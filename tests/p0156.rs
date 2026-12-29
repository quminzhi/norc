// 156. Binary Tree Upside Down (Medium)
// https://leetcode.com/problems/binary-tree-upside-down/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Flip a binary tree so that the original leftmost node becomes the new root. For each
// original parent and its left child, make the parent the child's right child and the
// original right sibling the child's left child. The original root becomes a leaf. Each right
// child, if present, is a leaf with a left sibling. Empty and single-node trees are
// unchanged.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn upside_down_binary_tree(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0156.rs");
