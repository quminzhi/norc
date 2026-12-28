struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn valid_subtrees() {
    assert_eq!(Solution::largest_bst_subtree(tree![]), 0);
    assert_eq!(Solution::largest_bst_subtree(tree![1]), 1);
    assert_eq!(Solution::largest_bst_subtree(tree![2, 1, 3]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn strict_bounds_in_both_branches() {
    assert_eq!(
        Solution::largest_bst_subtree(tree![10, 5, 15, 1, 8, null, 7]),
        3
    );
    assert_eq!(Solution::largest_bst_subtree(tree![5, 3, 7, 1, 6]), 3);
    assert_eq!(Solution::largest_bst_subtree(tree![1, 1, 1]), 1);
    assert_eq!(Solution::largest_bst_subtree(tree![4, 2, 8, 3, 1, 6, 9]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn maximum_height_bst() {
    assert_eq!(Solution::largest_bst_subtree(right_chain(10_000)), 10_000);
}
