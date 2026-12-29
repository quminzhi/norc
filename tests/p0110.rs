// 110. Balanced Binary Tree (Easy)
// https://leetcode.com/problems/balanced-binary-tree/
//
// Determine whether a binary tree is height-balanced. At every node, the heights of its left
// and right subtrees must differ by at most one. The empty tree is balanced.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0110.rs");
