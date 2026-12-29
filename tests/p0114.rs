// 114. Flatten Binary Tree to Linked List (Medium)
// https://leetcode.com/problems/flatten-binary-tree-to-linked-list/
//
// Reshape the given binary tree into one chain using its right child links. Follow the
// original preorder (node, left subtree, right subtree). Every left link and the final right
// link must be empty. Modify the root passed by mutable reference. The input can be empty.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn flatten(root: &mut Option<Rc<RefCell<TreeNode>>>) {
        todo!()
    }
}

// Local tests only
include!("cases/p0114.rs");
