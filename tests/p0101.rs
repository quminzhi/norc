// 101. Symmetric Tree (Easy)
// https://leetcode.com/problems/symmetric-tree/
//
// Decide whether a nonempty binary tree equals its mirror image about the root. Both node
// positions and values must match under reflection at every level.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0101.rs");
