// 113. Path Sum II (Medium)
// https://leetcode.com/problems/path-sum-ii/
//
// Collect every root-to-leaf path whose node values sum to target_sum. Each output path lists
// its values from root to leaf, where a leaf has no children. Values may be negative.
// Distinct paths may have the same values and must then appear separately. Return paths in
// any order, with no paths for an empty tree.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0113.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::path_sum(root, target);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn root_to_leaf_paths() {
    check(
        tree![5, 4, 8, 11, null, 13, 4, 7, 2, null, null, 5, 1],
        22,
        vec![vec![5, 4, 11, 2], vec![5, 8, 4, 5]],
    );
    check(tree![1, 2, 3], 5, Vec::<Vec<i32>>::new());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn empty_tree_and_non_leaf_prefix() {
    check(None, 0, Vec::<Vec<i32>>::new());
    check(tree![1, 2], 1, Vec::<Vec<i32>>::new());
    check(tree![0], 0, vec![vec![0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn negatives_and_equal_paths() {
    check(tree![-2, null, -3], -5, vec![vec![-2, -3]]);
    check(tree![1, -1, -1], 0, vec![vec![1, -1], vec![1, -1]]);
}
