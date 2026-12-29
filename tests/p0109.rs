// 109. Convert Sorted List to Binary Search Tree (Medium)
// https://leetcode.com/problems/convert-sorted-list-to-binary-search-tree/
//
// Convert a sorted singly linked list (possibly empty) into a height-balanced binary search
// tree. Its inorder traversal must reproduce the input values. At each node the two subtree
// heights may differ by at most one. Return any valid tree.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn sorted_list_to_bst(head: Option<Box<ListNode>>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0109.rs");
