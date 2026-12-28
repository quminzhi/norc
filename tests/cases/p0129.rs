struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0129")]
fn branches_of_different_lengths() {
    assert_eq!(Solution::sum_numbers(tree![1, 2, 3]), 25);
    assert_eq!(Solution::sum_numbers(tree![4, 9, 0, 5, 1]), 1026);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0129")]
fn zeros_and_repeated_digits() {
    assert_eq!(Solution::sum_numbers(tree![0, 1, 2]), 3);
    assert_eq!(Solution::sum_numbers(tree![1, 0, 0]), 20);
    assert_eq!(Solution::sum_numbers(tree![0]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0129")]
fn single_path() {
    assert_eq!(Solution::sum_numbers(tree![9]), 9);
    assert_eq!(Solution::sum_numbers(tree![1, null, 0, 3]), 103);
}
