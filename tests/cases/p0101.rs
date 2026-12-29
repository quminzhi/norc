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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn last_level_below_matching_intermediate_nodes() {
    for leaf in [-100, -1, 0, 1, 100] {
        assert!(Solution::is_symmetric(tree![
            0, -1, -1, null, 9, 9, null, leaf, null, null, leaf
        ]));
        assert!(!Solution::is_symmetric(tree![
            0, -1, -1, null, 9, 9, null, leaf, null, null, 7
        ]));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0101")]
fn palindromic_values_without_mirrored_holes() {
    assert!(!Solution::is_symmetric(tree![0, 1, 1, 2, 2]));
    assert!(!Solution::is_symmetric(tree![0, 1, 1, 2, 2, 2, null]));
    assert!(Solution::is_symmetric(tree![
        0, 1, 1, 2, null, null, 2, null, 3, 3
    ]));
    assert!(!Solution::is_symmetric(tree![
        0, 1, 1, 2, null, null, 2, null, 3, null, 3
    ]));
}
