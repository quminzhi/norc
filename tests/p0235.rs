// 235. Lowest Common Ancestor of a Binary Search Tree (Medium)
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-search-tree/
//
// The input is a binary search tree. Two distinct nodes p and q are guaranteed to occur in
// the tree. Return the deepest original node whose subtree contains both. A node belongs to
// its own subtree. Keys are unique.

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
include!("cases/p0235.rs");
