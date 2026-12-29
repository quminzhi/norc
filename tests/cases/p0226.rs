struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, expected: Tree) {
    assert_eq!(levels(&Solution::invert_tree(root)), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0226")]
fn both_children() {
    check(tree![4, 2, 7, 1, 3, 6, 9], tree![4, 7, 2, 9, 6, 3, 1]);
    check(tree![2, 1, 3], tree![2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0226")]
fn empty_and_sparse() {
    check(tree![], tree![]);
    check(tree![0], tree![0]);
    check(tree![1, 2, null, null, 3], tree![1, null, 2, 3]);
    check(tree![1, 1, 1, 2], tree![1, 1, 1, null, null, null, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0226")]
fn single_child_chains_reverse_every_edge() {
    check(
        tree![-1, -2, null, -3, null, -4],
        tree![-1, null, -2, null, -3, null, -4],
    );
    check(
        tree![7, null, 6, null, 5, null, 4],
        tree![7, 6, null, 5, null, 4],
    );
    check(
        tree![1, null, 2, 3, null, null, 4],
        tree![1, 2, null, null, 3, 4],
    );
    check(tree![0, -100, 100], tree![0, 100, -100]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0226")]
fn missing_grandchildren_move_to_the_mirrored_parent() {
    check(tree![0, 1, 2, null, 3, 4], tree![0, 2, 1, null, 4, 3]);
    check(tree![1, 1, 1, 1, null, 1], tree![1, 1, 1, null, 1, null, 1]);
    check(
        tree![9, 1, 2, 3, null, null, 4, 5, null, 6],
        tree![9, 2, 1, 4, null, null, 3, null, 6, null, 5],
    );
}
