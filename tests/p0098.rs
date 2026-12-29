// 98. Validate Binary Search Tree (Medium)
// https://leetcode.com/problems/validate-binary-search-tree/
//
// Decide whether a nonempty binary tree is a valid binary search tree. At every node, every
// key in the left subtree must be strictly smaller and every key in the right subtree
// strictly larger than its key. Values span the signed 32-bit range.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0098.rs");
