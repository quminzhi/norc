struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, mut expected: Vec<Vec<i32>>) {
    let mut result = Solution::find_leaves(root);
    for group in result.iter_mut().chain(&mut expected) {
        group.sort_unstable();
    }
    assert_eq!(result, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0366")]
fn parents_wait_for_both_children() {
    check(tree![1, 2, 3, 4, 5], vec![vec![4, 5, 3], vec![2], vec![1]]);
    check(
        tree![1, 2, 3, 4, null, 6, 7],
        vec![vec![4, 6, 7], vec![2, 3], vec![1]],
    );
    check(tree![4, 4, 4], vec![vec![4, 4], vec![4]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0366")]
fn skewed_or_singleton() {
    check(tree![1], vec![vec![1]]);
    check(tree![3, 2, null, 1], vec![vec![1], vec![2], vec![3]]);
    check(tree![0, null, -1], vec![vec![-1], vec![0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0366")]
fn removal_rounds_differ_from_root_depth() {
    check(
        tree![1, 2, 3, null, 4, null, null, 5],
        vec![vec![3, 5], vec![4], vec![2], vec![1]],
    );
    check(
        tree![7, null, 6, 5, null, null, 4],
        vec![vec![4], vec![5], vec![6], vec![7]],
    );
    check(
        tree![0, -1, 1, null, -2, 2, null],
        vec![vec![-2, 2], vec![1, -1], vec![0]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0366")]
fn identical_values_remain_distinct_across_rounds() {
    for value in [-100, 0, 1, 100] {
        let root = tree![value, value, value, value, value, null, value];
        check(root, vec![vec![value; 3], vec![value; 2], vec![value]]);
    }
}
