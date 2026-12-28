struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0107")]
fn sparse_levels() {
    assert_eq!(
        Solution::level_order_bottom(tree![3, 9, 20, null, null, 15, 7]),
        vec![vec![15, 7], vec![9, 20], vec![3]]
    );
    assert_eq!(
        Solution::level_order_bottom(tree![1, 2, 3, null, 5, null, 4, 6]),
        vec![vec![6], vec![5, 4], vec![2, 3], vec![1]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0107")]
fn four_levels_and_duplicate_values() {
    assert_eq!(
        Solution::level_order_bottom(tree![1, 2, 3, 4, null, 5, 6, 7, 8, null, 9]),
        vec![vec![7, 8, 9], vec![4, 5, 6], vec![2, 3], vec![1]]
    );
    assert_eq!(
        Solution::level_order_bottom(tree![0, -1, -1]),
        vec![vec![-1, -1], vec![0]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0107")]
fn empty_and_singleton() {
    assert_eq!(Solution::level_order_bottom(None), Vec::<Vec<i32>>::new());
    assert_eq!(Solution::level_order_bottom(tree![4]), vec![vec![4]]);
}
