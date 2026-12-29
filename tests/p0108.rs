// 108. Convert Sorted Array to Binary Search Tree (Easy)
// https://leetcode.com/problems/convert-sorted-array-to-binary-search-tree/
//
// Convert a nonempty, strictly increasing array into a height-balanced binary search tree.
// Its inorder traversal must reproduce the input values. At each node the two subtree heights
// may differ by at most one. Return any valid tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn sorted_array_to_bst(nums: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0108.rs");
