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
