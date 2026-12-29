// 107. Binary Tree Level Order Traversal II (Medium)
// https://leetcode.com/problems/binary-tree-level-order-traversal-ii/
//
// For a binary tree, group the node values by depth. Start with the deepest level and finish
// at the root. Keep the nodes of each level in left-to-right order. Skip missing children.
// Return an empty vector for an empty tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn level_order_bottom(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0107.rs");
