struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(mut root: Tree, expected: Tree) {
    Solution::recover_tree(&mut root);
    assert_eq!(levels(&root), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn neighbors_in_sorted_order() {
    check(tree![1, 3, null, null, 2], tree![3, 1, null, null, 2]);
    check(tree![3, 1, 4, null, null, 2], tree![2, 1, 4, null, null, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn nonadjacent_keys() {
    check(tree![4, 2, 6, 7, 3, 5, 1], tree![4, 2, 6, 1, 3, 5, 7]);
    check(tree![2, 3, 1], tree![2, 1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn two_nodes_and_extreme_values() {
    check(tree![1, 2], tree![2, 1]);
    check(
        tree![i32::MAX, null, i32::MIN],
        tree![i32::MIN, null, i32::MAX],
    );
}
