// 366. Find Leaves of Binary Tree (Medium)
// https://leetcode.com/problems/find-leaves-of-binary-tree/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Remove all current leaves of a binary tree at the same time and collect their values.
// Repeat until the tree is empty. Return one group per round in chronological order. Within a
// group, order does not matter and repeated values must be kept.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn find_leaves(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0366.rs");
