// 333. Largest BST Subtree (Medium)
// https://leetcode.com/problems/largest-bst-subtree/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Find the maximum number of nodes in a subtree that is a strict binary search tree. A
// subtree must include all descendants of its root. Every key in the left subtree must be
// smaller and every key in the right subtree greater. Return zero for an empty tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn largest_bst_subtree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0333.rs");
