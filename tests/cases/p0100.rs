struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn empty_comparisons() {
    assert!(Solution::is_same_tree(None, None));
    assert!(!Solution::is_same_tree(None, tree![1]));
    assert!(!Solution::is_same_tree(tree![1], None));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn matching_shape() {
    assert!(Solution::is_same_tree(tree![1, 2, 3], tree![1, 2, 3]));
    assert!(!Solution::is_same_tree(tree![1, 2, 1], tree![1, 1, 2]));
    assert!(!Solution::is_same_tree(
        tree![0, -1, 2, null, 3],
        tree![0, -1, 2, null, 4]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn same_values_different_positions() {
    assert!(!Solution::is_same_tree(tree![1, 2], tree![1, null, 2]));
    assert!(!Solution::is_same_tree(
        tree![1, 1, 1, 1],
        tree![1, 1, 1, null, 1]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn equal_payloads_at_different_missing_child_positions() {
    // All four shapes have the same preorder values.
    let shapes = [
        vec![Some(4), Some(4), None, Some(4)],
        vec![Some(4), Some(4), None, None, Some(4)],
        vec![Some(4), None, Some(4), Some(4)],
        vec![Some(4), None, Some(4), None, Some(4)],
    ];
    for a in &shapes {
        for b in &shapes {
            assert_eq!(
                Solution::is_same_tree(tree_support::tree(a), tree_support::tree(b)),
                a == b
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0100")]
fn changes_only_at_the_end_of_a_long_path() {
    for n in [4, 31, 99] {
        assert!(Solution::is_same_tree(right_chain(n), right_chain(n)));
        let extra = right_chain(n + 1);
        assert!(!Solution::is_same_tree(right_chain(n), extra));
    }
    let sparse = || tree![-3, null, 0, -4, null, null, 5];
    assert!(Solution::is_same_tree(sparse(), sparse()));
    assert!(!Solution::is_same_tree(
        sparse(),
        tree![-3, null, 0, -4, null, null, -5]
    ));
}
