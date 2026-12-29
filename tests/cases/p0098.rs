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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn deep_bounds_rule_out_duplicates_and_crossing_keys() {
    for key in [-9, -5, -3, -1, 0, 1, 3, 5, 9] {
        assert_eq!(
            Solution::is_valid_bst(tree![0, -10, 10, null, -5, 5, null, null, key]),
            (-4..0).contains(&key)
        );
        assert_eq!(
            Solution::is_valid_bst(tree![0, -10, 10, null, -5, 5, null, null, null, key]),
            (1..5).contains(&key)
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0098")]
fn strict_bounds_immediately_inside_the_integer_extremes() {
    assert!(Solution::is_valid_bst(tree![
        i32::MIN,
        null,
        i32::MAX,
        i32::MIN + 1
    ]));
    assert!(Solution::is_valid_bst(tree![
        i32::MAX,
        i32::MIN,
        null,
        null,
        i32::MAX - 1
    ]));
    assert!(!Solution::is_valid_bst(tree![
        i32::MAX,
        0,
        null,
        null,
        i32::MAX
    ]));
    assert!(!Solution::is_valid_bst(tree![i32::MIN, null, 0, i32::MIN]));
}
