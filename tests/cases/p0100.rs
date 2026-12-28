struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn empty_comparisons() {
    assert!(Solution::is_same_tree(None, None));
    assert!(!Solution::is_same_tree(None, tree![1]));
    assert!(!Solution::is_same_tree(tree![1], None));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn matching_shape() {
    assert!(Solution::is_same_tree(tree![1, 2, 3], tree![1, 2, 3]));
    assert!(!Solution::is_same_tree(tree![1, 2, 1], tree![1, 1, 2]));
    assert!(!Solution::is_same_tree(
        tree![0, -1, 2, null, 3],
        tree![0, -1, 2, null, 4]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn same_values_different_positions() {
    assert!(!Solution::is_same_tree(tree![1, 2], tree![1, null, 2]));
    assert!(!Solution::is_same_tree(
        tree![1, 1, 1, 1],
        tree![1, 1, 1, null, 1]
    ));
}
