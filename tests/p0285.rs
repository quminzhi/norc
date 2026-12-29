// 285. Inorder Successor in BST (Medium)
// https://leetcode.com/problems/inorder-successor-in-bst/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Given a binary search tree with distinct keys and a node p belonging to it, return the
// original node with the smallest key strictly larger than p.val. Return None if p is the
// maximum. Do not modify the tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn inorder_successor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0285.rs");
