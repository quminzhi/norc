// 101. Symmetric Tree (Easy)
// https://leetcode.com/problems/symmetric-tree/
//
// Decide whether a nonempty binary tree equals its mirror image about the root. Both node
// positions and values must match under reflection at every level.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0101.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn mirror_images() {
    assert!(Solution::is_symmetric(tree![1, 2, 2, 3, 4, 4, 3]));
    assert!(Solution::is_symmetric(tree![1, 2, 2, null, 3, 3, null]));
    assert!(Solution::is_symmetric(tree![-8]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn shape_mismatch() {
    assert!(!Solution::is_symmetric(tree![1, 2, 2, null, 3, null, 3]));
    assert!(!Solution::is_symmetric(tree![1, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn values_must_mirror() {
    assert!(!Solution::is_symmetric(tree![1, 2, 3]));
    assert!(!Solution::is_symmetric(tree![1, 2, 2, 3, 4, 5, 3]));
}
