struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn missing_children() {
    assert_eq!(
        Solution::postorder_traversal(tree![1, null, 2, 3]),
        vec![3, 2, 1]
    );
    assert_eq!(
        Solution::postorder_traversal(tree![3, 9, 20, null, null, 15, 7]),
        vec![9, 15, 7, 20, 3]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn repeated_and_negative_values() {
    assert_eq!(
        Solution::postorder_traversal(tree![5, -2, 0, null, 5]),
        vec![5, -2, 0, 5]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn empty_and_singleton() {
    assert_eq!(Solution::postorder_traversal(None), Vec::<i32>::new());
    assert_eq!(Solution::postorder_traversal(tree![8]), vec![8]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn postorder_completes_both_subtrees_before_the_root() {
    for (root, want) in [
        (tree![1, 2, 3, 4, 5, 6, 7], vec![4, 5, 2, 6, 7, 3, 1]),
        (
            tree![0, 1, 1, null, 2, -2, null, 3],
            vec![3, 2, 1, -2, 1, 0],
        ),
        (tree![5, 4, 7, 3, null, 6, 8, 2], vec![2, 3, 4, 6, 8, 7, 5]),
        (tree![0, 0, 0, 0, 0], vec![0; 5]),
    ] {
        assert_eq!(Solution::postorder_traversal(root), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0145")]
fn skewed_trees_visit_child_before_parent() {
    for n in [2, 3, 17, 100] {
        assert_eq!(
            Solution::postorder_traversal(right_chain(n)),
            (0..n).rev().collect::<Vec<_>>()
        );
    }
    assert_eq!(
        Solution::postorder_traversal(tree![1, 2, null, null, 3, 4, null, null, 5]),
        [5, 4, 3, 2, 1]
    );
}
