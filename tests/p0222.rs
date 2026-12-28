// 222. Count Complete Tree Nodes (Medium)
// https://leetcode.com/problems/count-complete-tree-nodes/
//
// Count the nodes in a complete binary tree with at most 50,000 nodes. All levels except
// possibly the last are full, and nodes on the last level are packed to the left. Use
// sublinear time.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_nodes(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0222.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0222")]
fn complete_levels() {
    assert_eq!(Solution::count_nodes(tree![]), 0);
    assert_eq!(Solution::count_nodes(tree![1]), 1);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3]), 3);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3, 4, 5, 6, 7]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0222")]
fn partial_last_level() {
    assert_eq!(Solution::count_nodes(tree![3, 3]), 2);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3, 4]), 4);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3, 4, 5, 6]), 6);
}
