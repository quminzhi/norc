// 99. Recover Binary Search Tree (Medium)
// https://leetcode.com/problems/recover-binary-search-tree/
//
// Exactly two different keys of a binary search tree have been exchanged. Restore the tree in
// place by correcting the values only. Keep the tree's shape unchanged. The tree has at least
// two nodes with distinct signed 32-bit values.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn recover_tree(root: &mut Option<Rc<RefCell<TreeNode>>>) {
        todo!()
    }
}

// Local tests only
include!("cases/p0099.rs");
