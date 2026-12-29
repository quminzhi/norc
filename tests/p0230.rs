// 230. Kth Smallest Element in a BST (Medium)
// https://leetcode.com/problems/kth-smallest-element-in-a-bst/
//
// Return the kth smallest value of a binary search tree with distinct keys. The one-based
// rank k is valid and the tree contains at most 10,000 nodes.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0230.rs");
