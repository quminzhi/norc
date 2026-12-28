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
