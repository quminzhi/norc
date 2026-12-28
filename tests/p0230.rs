// 230. Kth Smallest Element in a BST (Medium)
// https://leetcode.com/problems/kth-smallest-element-in-a-bst/
//
// Return the kth smallest value of a binary search tree with distinct keys. The one-based
// rank k is valid and the tree contains at most 10,000 nodes.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0230.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0230")]
fn inorder_ranks() {
    assert_eq!(Solution::kth_smallest(tree![3, 1, 4, null, 2], 1), 1);
    assert_eq!(
        Solution::kth_smallest(tree![5, 3, 6, 2, 4, null, null, 1], 3),
        3
    );
    assert_eq!(
        Solution::kth_smallest(tree![5, 3, 6, 2, 4, null, null, 1], 6),
        6
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0230")]
fn skewed_trees() {
    assert_eq!(Solution::kth_smallest(tree![1], 1), 1);
    assert_eq!(Solution::kth_smallest(tree![3, 2, null, 1], 2), 2);
    assert_eq!(Solution::kth_smallest(tree![1, null, 2, null, 3], 3), 3);
}
