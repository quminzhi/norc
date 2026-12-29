struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::path_sum(root, target);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn root_to_leaf_paths() {
    check(
        tree![5, 4, 8, 11, null, 13, 4, 7, 2, null, null, 5, 1],
        22,
        vec![vec![5, 4, 11, 2], vec![5, 8, 4, 5]],
    );
    check(tree![1, 2, 3], 5, Vec::<Vec<i32>>::new());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn empty_tree_and_non_leaf_prefix() {
    check(None, 0, Vec::<Vec<i32>>::new());
    check(tree![1, 2], 1, Vec::<Vec<i32>>::new());
    check(tree![0], 0, vec![vec![0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn negatives_and_equal_paths() {
    check(tree![-2, null, -3], -5, vec![vec![-2, -3]]);
    check(tree![1, -1, -1], 0, vec![vec![1, -1], vec![1, -1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn numerous_paths_with_identical_values_are_distinct() {
    for depth in 3..=7 {
        let root = tree_support::tree(&vec![Some(0); (1 << depth) - 1]);
        check(root, 0, vec![vec![0; depth]; 1 << (depth - 1)]);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0113")]
fn backtracking_across_unequal_depths_and_signed_values() {
    // Leaf paths sum to 3, 5, 3 and 3. The root alone also sums to 3.
    let input = || tree![3, 4, -1, -4, -2, 1, 0, null, null, null, null, null, null, 1];
    check(
        input(),
        3,
        vec![vec![3, 4, -4], vec![3, -1, 1], vec![3, -1, 0, 1]],
    );
    check(input(), 5, vec![vec![3, 4, -2]]);
    for target in [0, 2, 7] {
        check(input(), target, vec![]);
    }
}
