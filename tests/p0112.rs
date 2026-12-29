// 112. Path Sum (Easy)
// https://leetcode.com/problems/path-sum/
//
// Return true if at least one path from the root to a leaf has a sum of node values equal to
// target_sum. A leaf has no children. Negative values are allowed. An empty tree has no
// qualifying path, even for target zero.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn has_path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0112.rs");
