struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn sparse_levels() {
    assert_eq!(
        Solution::right_side_view(tree![3, 9, 20, null, null, 15, 7]),
        vec![3, 20, 7]
    );
    assert_eq!(
        Solution::right_side_view(tree![1, 2, 3, null, 5, null, 4, 6]),
        vec![1, 3, 4, 6]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn four_levels_and_duplicate_values() {
    assert_eq!(
        Solution::right_side_view(tree![1, 2, 3, 4, null, 5, 6, 7, 8, null, 9]),
        vec![1, 3, 6, 9]
    );
    assert_eq!(Solution::right_side_view(tree![0, -1, -1]), vec![0, -1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn empty_and_singleton() {
    assert_eq!(Solution::right_side_view(None), Vec::<i32>::new());
    assert_eq!(Solution::right_side_view(tree![4]), vec![4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn paths_cross_over_to_the_larger_left_subtree() {
    for (root, expected) in [
        (
            tree![1, 2, 3, 4, 5, 6, null, 7, null, 8, 9],
            vec![1, 3, 6, 9],
        ),
        (tree![9, 8, 7, null, 6, null, null, -1], vec![9, 7, 6, -1]),
        (tree![5, 5, 5, 5, null, 5, 5, 5], vec![5, 5, 5, 5]),
        (tree![0, 10, 1, null, 9, 2, null], vec![0, 1, 2]),
        (tree![1, 2, 3, 4, 5, 6, 7], vec![1, 3, 7]),
    ] {
        assert_eq!(Solution::right_side_view(root), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0199")]
fn one_node_visible_per_level_on_any_single_path() {
    assert_eq!(
        Solution::right_side_view(tree![4, 3, null, 2, null, 1]),
        [4, 3, 2, 1]
    );
    assert_eq!(
        Solution::right_side_view(tree![1, null, 2, 3, null, null, 4, 5]),
        [1, 2, 3, 4, 5]
    );
    for n in [2, 10, 100] {
        assert_eq!(
            Solution::right_side_view(right_chain(n)),
            (0..n).collect::<Vec<_>>()
        );
    }
}
