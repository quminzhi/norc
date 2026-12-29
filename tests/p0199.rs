// 199. Binary Tree Right Side View (Medium)
// https://leetcode.com/problems/binary-tree-right-side-view/
//
// View a binary tree from its right side. Return the single rightmost value at each depth,
// starting at the root. A deeper level may be visible through the left subtree even if the
// right subtree ends earlier. Skip missing children. Return an empty vector for an empty
// tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn right_side_view(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
include!("cases/p0199.rs");
