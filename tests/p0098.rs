// 98. Validate Binary Search Tree (Medium)
// https://leetcode.com/problems/validate-binary-search-tree/
//
// Decide whether a nonempty binary tree is a valid binary search tree. At every node, every
// key in the left subtree must be strictly smaller and every key in the right subtree
// strictly larger than its key. Values span the signed 32-bit range.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0098.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn strict_inequality() {
    assert!(Solution::is_valid_bst(tree![2, 1, 3]));
    assert!(!Solution::is_valid_bst(tree![2, 2, 3]));
    assert!(!Solution::is_valid_bst(tree![2, 1, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn constraints_from_all_ancestors() {
    assert!(!Solution::is_valid_bst(tree![5, 1, 4, null, null, 3, 6]));
    assert!(!Solution::is_valid_bst(tree![5, 3, 7, null, 6]));
    assert!(Solution::is_valid_bst(tree![6, 2, 9, 1, 5, 7, 12]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn integer_endpoints() {
    assert!(Solution::is_valid_bst(tree![i32::MIN]));
    assert!(Solution::is_valid_bst(tree![i32::MAX]));
    assert!(Solution::is_valid_bst(tree![0, i32::MIN, i32::MAX]));
}
