struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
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
