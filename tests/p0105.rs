// 105. Construct Binary Tree from Preorder and Inorder Traversal (Medium)
// https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/
//
// Reconstruct a binary tree from its preorder and inorder traversals and return its root. The
// input vectors describe the same nonempty tree of at most 3000 nodes. Every value is
// distinct. Inorder visits left subtree, node, right subtree. Preorder visits the node before
// its left and right subtrees.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0105.rs");
