// 236. Lowest Common Ancestor of a Binary Tree (Medium)
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/
//
// The input is an arbitrary binary tree of up to 100,000 nodes. Two distinct nodes p and q
// are guaranteed to occur in the tree. Return the deepest original node whose subtree
// contains both. A node belongs to its own subtree. Keys are unique.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0236.rs");
