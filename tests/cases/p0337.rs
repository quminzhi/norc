struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn alternative_levels() {
    assert_eq!(Solution::rob(tree![3, 2, 3, null, 3, null, 1]), 7);
    assert_eq!(Solution::rob(tree![3, 4, 5, 1, 3, null, 1]), 9);
    assert_eq!(Solution::rob(tree![6, 1, 1, 5, 5, 5, 5]), 26);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn single_and_skewed() {
    assert_eq!(Solution::rob(tree![0]), 0);
    assert_eq!(Solution::rob(tree![9]), 9);
    assert_eq!(Solution::rob(tree![4, 1, null, 2, null, 3]), 7);
}
