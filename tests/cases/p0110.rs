struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn shallow_trees() {
    assert!(Solution::is_balanced(None));
    assert!(Solution::is_balanced(tree![1]));
    assert!(Solution::is_balanced(tree![1, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn balanced_and_unbalanced_roots() {
    assert!(Solution::is_balanced(tree![3, 9, 20, null, null, 15, 7]));
    assert!(!Solution::is_balanced(tree![1, null, 2, null, 3]));
    assert!(!Solution::is_balanced(tree![
        1, 2, 2, 3, 3, null, null, 4, 4
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn imbalance_below_a_balanced_root() {
    assert!(!Solution::is_balanced(tree![
        1, 2, 3, 4, null, null, 5, 6, null, null, 7
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn incomplete_bottom_levels_are_still_balanced() {
    for size in [4, 5, 7, 8, 9, 15, 16, 30, 31, 255, 256, 257, 1000] {
        let root = tree_support::tree(&vec![Some(-2); size]);
        assert!(Solution::is_balanced(root), "size={size}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0110")]
fn a_single_bad_branch_on_either_side() {
    assert!(!Solution::is_balanced(tree![
        1, 2, 3, 4, null, 5, 6, null, 7
    ]));
    assert!(!Solution::is_balanced(tree![
        1, 2, 3, 4, 5, null, 6, null, null, null, null, 7
    ]));
    assert!(Solution::is_balanced(tree![
        1, 2, 3, 4, 5, null, 6, null, 7
    ]));
    assert!(Solution::is_balanced(tree![
        1, 2, 3, null, 4, 5, 6, null, null, null, 7
    ]));
    assert!(!Solution::is_balanced(right_chain(65)));
}
