// 111. Minimum Depth of Binary Tree (Easy)
// https://leetcode.com/problems/minimum-depth-of-binary-tree/
//
// Return the minimum depth of a binary tree. Measure a path in nodes, starting at the root
// and ending at a leaf with no children. A missing child does not end a path. An empty tree
// has depth zero.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn min_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0111.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn empty_and_singleton() {
    assert_eq!(Solution::min_depth(None), 0);
    assert_eq!(Solution::min_depth(tree![4]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn different_leaf_depths() {
    assert_eq!(Solution::min_depth(tree![3, 9, 20, null, null, 15, 7]), 2);
    assert_eq!(Solution::min_depth(tree![1, 2, 3, 4, 5, null, 6]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn missing_child_is_not_a_leaf() {
    assert_eq!(
        Solution::min_depth(tree![2, null, 3, null, 4, null, 5, null, 6]),
        5
    );
    assert_eq!(Solution::min_depth(tree![1, 2, null, 3]), 3);
}
