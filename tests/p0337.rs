// 337. House Robber III (Medium)
// https://leetcode.com/problems/house-robber-iii/
//
// Each node of a binary tree holds a nonnegative amount. Maximize the sum collected from
// selected nodes without selecting a parent and its immediate child together. The tree has up
// to 10,000 nodes with values at most 10,000.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn rob(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0337.rs");
