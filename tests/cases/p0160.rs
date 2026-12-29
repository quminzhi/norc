struct Solution;

#[path = "../common/shared_list.rs"]
mod shared;
use shared::{Fixture, Link};

#[track_caller]
fn check(prefix_a: &[i32], prefix_b: &[i32], common: &[i32]) {
    let mut fixture = Fixture::default();
    let shared = fixture.prepend(common, None);
    let a = fixture.prepend(prefix_a, shared.clone());
    let b = fixture.prepend(prefix_b, shared.clone());
    let found = Solution::get_intersection_node(a, b);
    assert!(shared::same(&found, &shared));
    fixture.assert_unchanged();
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn equal_values_in_distinct_nodes() {
    check(&[1], &[1], &[]);
    check(&[2, 3], &[4, 2, 3], &[]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn one_head_is_shared() {
    check(&[], &[], &[1, 2]);
    check(&[], &[1, 2, 3], &[4, 5]);
    check(&[6], &[], &[6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn shared_suffix_at_different_depths() {
    check(&[4, 1], &[5, 6, 1], &[8, 4, 5]);
    check(&[1; 128], &[1, 1], &[1]);
    check(&[3, 1], &[4, 1], &[1, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn every_pair_of_prefix_lengths_can_share_equal_valued_nodes() {
    for a in 0..=5 {
        for b in 0..=5 {
            for tail in 1..=3 {
                check(&vec![4; a], &vec![4; b], &vec![4; tail]);
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn disjoint_lists_with_identical_suffixes_in_both_orders() {
    let longer: Vec<_> = (0..2048).map(|i| i % 11 + 1).collect();
    for n in [1, 11, 101, 2048] {
        let shorter = &longer[longer.len() - n..];
        check(&longer, shorter, &[]);
        check(shorter, &longer, &[]);
    }
}
