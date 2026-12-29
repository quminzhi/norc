// 103. Binary Tree Zigzag Level Order Traversal (Medium)
// https://leetcode.com/problems/binary-tree-zigzag-level-order-traversal/
//
// For a binary tree, group the node values by depth. Start at the root and go down one level
// at a time. Read the root level left to right, the next right to left, then alternate
// direction at every level. Skip missing children. Return an empty vector for an empty tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn zigzag_level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0103.rs");
