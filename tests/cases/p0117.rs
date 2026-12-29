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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn every_last_level_below_four_parents() {
    for mask in 0..256 {
        let mut input = vec![Some(4); 7];
        input.extend((0..8).map(|i| (mask & (1 << i) != 0).then_some(4)));
        check(&input);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn distant_cousins_continue_linking_below_large_gaps() {
    for levels in 3..=8 {
        let mut input = vec![Some(-1); (1 << levels) - 1];
        // Only the two outermost nodes have children on the following level.
        input.push(Some(9));
        input.extend(vec![None; (1 << levels) - 2]);
        input.push(Some(9));
        input.extend([None, Some(3), Some(8), None, Some(7), None, None, Some(1)]);
        check(&input);
    }
}
