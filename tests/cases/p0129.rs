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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0129")]
fn leading_and_interior_zeroes_in_mixed_depth_paths() {
    assert_eq!(Solution::sum_numbers(tree![0, 0, 0, 1, 2, null, 3]), 6);
    assert_eq!(Solution::sum_numbers(tree![5, 0, 4, 0, 9]), 500 + 509 + 54);
    assert_eq!(
        Solution::sum_numbers(tree![2, 0, 0, null, 0, 0, null, 5, 5]),
        2005 + 2005 + 200
    );
    assert_eq!(Solution::sum_numbers(tree![1, 1, 1, 1, 1, 1, 1]), 444);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0129")]
fn depth_ten_and_the_signed_result_boundary() {
    for number in [1_000_000_000_i32, 1_010_101_010, 1_234_567_890, i32::MAX] {
        let mut input = vec![];
        for digit in number.to_string().bytes() {
            input.push(Some(i32::from(digit - b'0')));
            input.push(None);
        }
        assert_eq!(Solution::sum_numbers(tree_support::tree(&input)), number);
    }
}
