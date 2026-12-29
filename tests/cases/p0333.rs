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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn deeper_descendants_break_an_ancestor_bound() {
    for (root, want) in [
        (tree![10, 5, 20, 1, 10, 15, 30], 3),
        (tree![10, 5, 20, 1, 9, 10, 30], 3),
        (tree![10, 5, 20, 1, 9, 12, 30, null, null, null, null, 7], 4),
        (tree![0, -1, 1, -2, null, null, 2], 5),
        (tree![0, -4, 4, -5, 1, 0, 6], 3),
        (tree![0, -10000, 10000], 3),
    ] {
        assert_eq!(Solution::largest_bst_subtree(root), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0333")]
fn every_labeling_of_a_three_node_tree() {
    for parent in -2..=2 {
        for left in -2..=2 {
            for right in -2..=2 {
                let expected = if left < parent && parent < right {
                    3
                } else {
                    1
                };
                assert_eq!(
                    Solution::largest_bst_subtree(tree![parent, left, right]),
                    expected,
                    "{parent}, {left}, {right}"
                );
            }
        }
    }
}
