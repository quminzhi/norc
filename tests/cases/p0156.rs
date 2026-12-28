struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, expected: Tree) {
    let actual = Solution::upside_down_binary_tree(root);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn flip_several_levels() {
    check(tree![1, 2, 3, 4, 5], tree![4, 5, 2, null, null, 3, 1]);
    check(tree![1, 2, 3], tree![2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn optional_right_siblings() {
    check(tree![1, 2, null, 3], tree![3, null, 2, null, 1]);
    check(tree![1, 2, 3, 4], tree![4, null, 2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn no_edges() {
    check(None, None);
    check(tree![1], tree![1]);
}
