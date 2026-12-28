struct Solution;

#[path = "../common/next_tree.rs"]
mod nodes;
use nodes::{check, Link};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn empty_and_shallow_trees() {
    check(&[]);
    check(&[Some(-3)]);
    check(&[Some(1), Some(2), Some(3)]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn gaps_within_and_between_subtrees() {
    check(&[Some(1), Some(2), Some(3), None, Some(4), None, Some(5)]);
    check(&[
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        Some(7),
        None,
        Some(8),
        Some(9),
    ]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn single_child_paths_and_duplicate_values() {
    check(&[Some(3), None, Some(3), Some(2), None, None, Some(2)]);
    check(&[Some(4), Some(4), Some(4), None, Some(4), Some(4)]);
}
