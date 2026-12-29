// 106. Construct Binary Tree from Inorder and Postorder Traversal (Medium)
// https://leetcode.com/problems/construct-binary-tree-from-inorder-and-postorder-traversal/
//
// Reconstruct a binary tree from its inorder and postorder traversals and return its root.
// The input vectors describe the same nonempty tree of at most 3000 nodes. Every value is
// distinct. Inorder visits left subtree, node, right subtree. Postorder visits the left and
// right subtrees before the node.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn build_tree(inorder: Vec<i32>, postorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0106.rs");
