struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn missing_children() {
    assert_eq!(
        Solution::preorder_traversal(tree![1, null, 2, 3]),
        vec![1, 2, 3]
    );
    assert_eq!(
        Solution::preorder_traversal(tree![3, 9, 20, null, null, 15, 7]),
        vec![3, 9, 20, 15, 7]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn repeated_and_negative_values() {
    assert_eq!(
        Solution::preorder_traversal(tree![5, -2, 0, null, 5]),
        vec![5, -2, 5, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn empty_and_singleton() {
    assert_eq!(Solution::preorder_traversal(None), Vec::<i32>::new());
    assert_eq!(Solution::preorder_traversal(tree![8]), vec![8]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn preorder_keeps_both_subtrees_contiguous() {
    for (root, want) in [
        (tree![1, 2, 3, 4, 5, 6, 7], vec![1, 2, 4, 5, 3, 6, 7]),
        (
            tree![0, 1, 1, null, 2, -2, null, 3],
            vec![0, 1, 2, 3, 1, -2],
        ),
        (tree![5, 4, 7, 3, null, 6, 8, 2], vec![5, 4, 3, 2, 7, 6, 8]),
        (tree![0, 0, 0, 0, 0], vec![0; 5]),
    ] {
        assert_eq!(Solution::preorder_traversal(root), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0144")]
fn skewed_trees_visit_parent_before_child() {
    for n in [2, 3, 17, 100] {
        assert_eq!(
            Solution::preorder_traversal(right_chain(n)),
            (0..n).collect::<Vec<_>>()
        );
    }
    assert_eq!(
        Solution::preorder_traversal(tree![1, 2, null, null, 3, 4, null, null, 5]),
        [1, 2, 3, 4, 5]
    );
}
