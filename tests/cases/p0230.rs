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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0230")]
fn rank_is_independent_of_value_and_depth() {
    for (i, want) in [0, 5, 8, 12, 17, 29, 30, 41, 9999].into_iter().enumerate() {
        let root = tree![17, 5, 30, 0, 12, 29, 41, null, null, 8, null, null, null, null, 9999];
        assert_eq!(Solution::kth_smallest(root, i as i32 + 1), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0230")]
fn skewed_search_in_both_directions() {
    for k in [1, 2, 4, 6] {
        let descending = tree![60, 50, null, 40, null, 30, null, 20, null, 10];
        let ascending = tree![10, null, 20, null, 30, null, 40, null, 50, null, 60];
        assert_eq!(Solution::kth_smallest(descending, k), k * 10);
        assert_eq!(Solution::kth_smallest(ascending, k), k * 10);
    }
}
