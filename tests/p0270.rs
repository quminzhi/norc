// 270. Closest Binary Search Tree Value (Easy)
// https://leetcode.com/problems/closest-binary-search-tree-value/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Find the key of a nonempty binary search tree with the smallest absolute distance from a
// finite target. If two keys tie, return the smaller key.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn closest_value(root: Option<Rc<RefCell<TreeNode>>>, target: f64) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0270.rs");
