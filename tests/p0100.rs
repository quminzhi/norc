// 100. Same Tree (Easy)
// https://leetcode.com/problems/same-tree/
//
// Return true exactly when the two binary trees have the same shape and equal values at every
// corresponding position. Both trees may be empty. Left and right child positions are
// distinct.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn is_same_tree(
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0100.rs");
