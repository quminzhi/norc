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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0270")]
fn exact_ties_prefer_smaller_even_when_seen_later() {
    for (target, expected) in [(-7.0, -10), (-1.0, -4), (3.5, 2), (7.0, 5), (12.0, 9)] {
        assert_eq!(
            Solution::closest_value(tree![5, -4, 15, -10, 2, 9], target),
            expected
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0270")]
fn targets_barely_to_either_side_of_a_gap() {
    for (target, expected) in [
        (-1000.0, -8),
        (-4.500001, -8),
        (-4.499999, -1),
        (-1.0, -1),
        (0.499999, -1),
        (0.500001, 2),
        (1000.0, 9),
    ] {
        assert_eq!(
            Solution::closest_value(tree![9, -8, null, null, 2, -1], target),
            expected
        );
    }
}
