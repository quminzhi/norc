// 250. Count Univalue Subtrees (Medium)
// https://leetcode.com/problems/count-univalue-subtrees/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Count nonempty subtrees in which every node has the same value. A subtree consists of a
// node and all its descendants. Every leaf qualifies. An empty tree has count zero.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_unival_subtrees(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0250.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0250")]
fn empty_or_uniform() {
    assert_eq!(Solution::count_unival_subtrees(tree![]), 0);
    assert_eq!(Solution::count_unival_subtrees(tree![5]), 1);
    assert_eq!(Solution::count_unival_subtrees(tree![2, 2, 2, 2]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0250")]
fn nonuniform_ancestors() {
    assert_eq!(
        Solution::count_unival_subtrees(tree![5, 1, 5, 5, 5, null, 5]),
        4
    );
    assert_eq!(Solution::count_unival_subtrees(tree![3, 3, 3, 4]), 2);
    assert_eq!(Solution::count_unival_subtrees(tree![1, null, 2, 2]), 2);
}
