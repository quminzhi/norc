// 257. Binary Tree Paths (Easy)
// https://leetcode.com/problems/binary-tree-paths/
//
// Return all root-to-leaf paths in a nonempty binary tree of at most 100 nodes. Join the
// signed decimal values along each path with "->". A leaf has no children. Keep duplicate
// paths from different leaves and allow any output order.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn binary_tree_paths(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<String> {
        todo!()
    }
}

// Local tests only
include!("cases/p0257.rs");
