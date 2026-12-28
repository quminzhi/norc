struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn strict_inequality() {
    assert!(Solution::is_valid_bst(tree![2, 1, 3]));
    assert!(!Solution::is_valid_bst(tree![2, 2, 3]));
    assert!(!Solution::is_valid_bst(tree![2, 1, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn constraints_from_all_ancestors() {
    assert!(!Solution::is_valid_bst(tree![5, 1, 4, null, null, 3, 6]));
    assert!(!Solution::is_valid_bst(tree![5, 3, 7, null, 6]));
    assert!(Solution::is_valid_bst(tree![6, 2, 9, 1, 5, 7, 12]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn integer_endpoints() {
    assert!(Solution::is_valid_bst(tree![i32::MIN]));
    assert!(Solution::is_valid_bst(tree![i32::MAX]));
    assert!(Solution::is_valid_bst(tree![0, i32::MIN, i32::MAX]));
}
