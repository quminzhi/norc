struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn mirror_images() {
    assert!(Solution::is_symmetric(tree![1, 2, 2, 3, 4, 4, 3]));
    assert!(Solution::is_symmetric(tree![1, 2, 2, null, 3, 3, null]));
    assert!(Solution::is_symmetric(tree![-8]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn shape_mismatch() {
    assert!(!Solution::is_symmetric(tree![1, 2, 2, null, 3, null, 3]));
    assert!(!Solution::is_symmetric(tree![1, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn values_must_mirror() {
    assert!(!Solution::is_symmetric(tree![1, 2, 3]));
    assert!(!Solution::is_symmetric(tree![1, 2, 2, 3, 4, 5, 3]));
}
