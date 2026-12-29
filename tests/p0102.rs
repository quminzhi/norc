// 102. Binary Tree Level Order Traversal (Medium)
// https://leetcode.com/problems/binary-tree-level-order-traversal/
//
// For a binary tree, group the node values by depth. List depths from top to bottom and nodes
// within each depth from left to right. Skip missing children. Return an empty vector for an
// empty tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0102.rs");
