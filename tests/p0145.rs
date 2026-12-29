// 145. Binary Tree Postorder Traversal (Easy)
// https://leetcode.com/problems/binary-tree-postorder-traversal/
//
// Return the postorder sequence of values of a binary tree. At every nonempty node use the
// order left subtree, right subtree, node. Include every node exactly once even when values
// repeat. An empty tree has an empty sequence.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn postorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
include!("cases/p0145.rs");
