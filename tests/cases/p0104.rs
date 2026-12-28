struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn empty_and_singleton() {
    assert_eq!(Solution::max_depth(None), 0);
    assert_eq!(Solution::max_depth(tree![4]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn different_leaf_depths() {
    assert_eq!(Solution::max_depth(tree![3, 9, 20, null, null, 15, 7]), 3);
    assert_eq!(Solution::max_depth(tree![1, 2, 3, 4, 5, null, 6]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn missing_child_is_not_a_leaf() {
    assert_eq!(
        Solution::max_depth(tree![2, null, 3, null, 4, null, 5, null, 6]),
        5
    );
    assert_eq!(Solution::max_depth(tree![1, 2, null, 3]), 3);
}
