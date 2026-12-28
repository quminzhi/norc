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
