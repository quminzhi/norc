struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0094")]
fn missing_children() {
    assert_eq!(
        Solution::inorder_traversal(tree![1, null, 2, 3]),
        vec![1, 3, 2]
    );
    assert_eq!(
        Solution::inorder_traversal(tree![3, 9, 20, null, null, 15, 7]),
        vec![9, 3, 15, 20, 7]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0094")]
fn repeated_and_negative_values() {
    assert_eq!(
        Solution::inorder_traversal(tree![5, -2, 0, null, 5]),
        vec![-2, 5, 5, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0094")]
fn empty_and_singleton() {
    assert_eq!(Solution::inorder_traversal(None), Vec::<i32>::new());
    assert_eq!(Solution::inorder_traversal(tree![8]), vec![8]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0094")]
fn one_sided_chains_follow_or_reverse_insertion_order() {
    for n in [2, 6, 17, 100] {
        let mut input = vec![Some(0)];
        input.extend((1..n).flat_map(|x| [Some(x), None]));
        let left = tree_support::tree(&input);
        assert_eq!(
            Solution::inorder_traversal(left),
            (0..n).rev().collect::<Vec<_>>()
        );
        assert_eq!(
            Solution::inorder_traversal(right_chain(n)),
            (0..n).collect::<Vec<_>>()
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0094")]
fn nested_inside_children_and_equal_leaf_values() {
    assert_eq!(
        Solution::inorder_traversal(tree![0, -4, 4, null, -2, 2, null, -3, -1, 1, 3]),
        (-4..=4).collect::<Vec<_>>()
    );
    assert_eq!(
        Solution::inorder_traversal(tree![-1, -1, -1, -1, -1, null, -1]),
        vec![-1; 6]
    );
    assert_eq!(
        Solution::inorder_traversal(tree![7, null, 3, 9, null, null, 1]),
        vec![7, 9, 1, 3]
    );
}
