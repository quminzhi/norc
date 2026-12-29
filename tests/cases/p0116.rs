struct Solution;

#[path = "../common/next_tree.rs"]
mod nodes;
use nodes::{check, Link};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn empty_and_shallow_trees() {
    check(&[]);
    check(&[Some(-3)]);
    check(&[Some(1), Some(2), Some(3)]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn joins_across_parent_boundaries() {
    check(&(1..=7).map(Some).collect::<Vec<_>>());
    check(&(1..=31).map(Some).collect::<Vec<_>>());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn identity_matters_even_for_equal_values() {
    check(&[Some(0); 15]);
    check(&[Some(-1), Some(-1), Some(1)]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn wide_levels_cross_many_distinct_parent_pairs() {
    for height in 6..=10 {
        let input: Vec<_> = (1..1 << height).map(|k| Some(k - 512)).collect();
        check(&input);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn repeated_alternating_payloads_do_not_identify_neighbors() {
    for height in 3..=7 {
        let input: Vec<_> = (1..1 << height)
            .map(|k| Some(if k % 2 == 0 { -1000 } else { 1000 }))
            .collect();
        check(&input);
    }
}
