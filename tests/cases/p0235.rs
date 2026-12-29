struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, p: i32, q: i32, expected: i32) {
    assert_lca(root, p, q, expected, Solution::lowest_common_ancestor);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn split_or_ancestor() {
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 2, 8, 6);
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 4, 2, 2);
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 3, 5, 4);
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 9, 7, 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn skewed_trees() {
    check(tree![2, 1], 1, 2, 2);
    check(tree![-2, null, 0, null, 1], 1, 0, 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn maximum_height_tree() {
    check(right_chain(100_000), 99_997, 99_999, 99_997);
    check(right_chain(100_000), 0, 99_999, 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn deep_sibling_of_the_answer() {
    let root = tree![99_997, null, 99_998, null, 99_999];
    root.as_ref().unwrap().borrow_mut().left = right_chain(99_997);
    check(root, 99_998, 99_999, 99_998);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn both_targets_below_the_same_branch_with_extreme_keys() {
    for (a, b, answer) in [
        (-1_000_000_000, 1_000_000_000, 0),
        (-1_000_000_000, -1, -5),
        (1, 1_000_000_000, 5),
        (-1, 5, 0),
        (-5, -1, -5),
    ] {
        check(
            tree![0, -5, 5, -1_000_000_000, -1, 1, 1_000_000_000],
            a,
            b,
            answer,
        );
        check(
            tree![0, -5, 5, -1_000_000_000, -1, 1, 1_000_000_000],
            b,
            a,
            answer,
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn direction_changes_along_the_common_path() {
    for (a, b, answer) in [(7, 9, 8), (2, 9, 2), (11, 7, 10), (10, 2, 2), (8, 7, 8)] {
        check(tree![20, 2, null, null, 10, 8, 11, 7, 9], a, b, answer);
    }
}
