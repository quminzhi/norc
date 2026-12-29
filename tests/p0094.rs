// 94. Binary Tree Inorder Traversal (Easy)
// https://leetcode.com/problems/binary-tree-inorder-traversal/
//
// Return the inorder sequence of values of a binary tree. At every nonempty node use the
// order left subtree, node, right subtree. Include every node exactly once even when values
// repeat. An empty tree has an empty sequence.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn inorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
include!("cases/p0094.rs");
