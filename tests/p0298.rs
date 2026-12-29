// 298. Binary Tree Longest Consecutive Sequence (Medium)
// https://leetcode.com/problems/binary-tree-longest-consecutive-sequence/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Find the greatest number of nodes on a downward path whose keys increase by exactly one on
// every edge. The path may start at any node and must always follow parent-to-child links. An
// empty tree has length zero.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn longest_consecutive(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0298.rs");
