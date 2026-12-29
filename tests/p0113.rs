// 113. Path Sum II (Medium)
// https://leetcode.com/problems/path-sum-ii/
//
// Collect every root-to-leaf path whose node values sum to target_sum. Each output path lists
// its values from root to leaf, where a leaf has no children. Values may be negative.
// Distinct paths may have the same values and must then appear separately. Return paths in
// any order, with no paths for an empty tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0113.rs");
