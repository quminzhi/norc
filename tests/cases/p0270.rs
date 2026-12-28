struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0270")]
fn between_keys() {
    assert_eq!(Solution::closest_value(tree![4, 2, 5, 1, 3], 3.71), 4);
    assert_eq!(Solution::closest_value(tree![4, 2, 5, 1, 3], 2.5), 2);
    assert_eq!(Solution::closest_value(tree![4, 2, 5, 1, 3], 4.5), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0270")]
fn exact_and_extreme() {
    assert_eq!(Solution::closest_value(tree![8], -1.0), 8);
    assert_eq!(Solution::closest_value(tree![3, 1, 7], 1.0), 1);
    assert_eq!(Solution::closest_value(tree![3, 1, 7], 50.2), 7);
    assert_eq!(Solution::closest_value(tree![1, null, 9, 6], 5.7), 6);
}
