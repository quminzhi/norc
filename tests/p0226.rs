// 226. Invert Binary Tree (Easy)
// https://leetcode.com/problems/invert-binary-tree/
//
// Return the mirror image of a binary tree by exchanging the left and right children of every
// node. The tree may contain repeated values or be empty.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0226.rs");
