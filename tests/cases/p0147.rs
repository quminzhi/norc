struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[track_caller]
fn check(values: &[i32], expected: &[i32]) {
    assert_eq!(
        Solution::insertion_sort_list(list(values)),
        list(expected),
        "input: {values:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn short_lists() {
    check(&[7], &[7]);
    check(&[2, 1], &[1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn mixed_signs_and_duplicates() {
    check(&[4, 2, 1, 3], &[1, 2, 3, 4]);
    check(&[-1, 5, 3, 4, 0], &[-1, 0, 3, 4, 5]);
    check(&[3, -1, 3, 0, -1], &[-1, -1, 0, 3, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn extremes_and_presorted_lists() {
    check(&[9, 9, 9], &[9, 9, 9]);
    check(&[-4, 0, 2, 5], &[-4, 0, 2, 5]);
    check(&[5000, 1, 0, -5000], &[-5000, 0, 1, 5000]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn every_five_node_list_over_three_values() {
    for code in 0..3_i32.pow(5) {
        let values: Vec<_> = (0..5).map(|i| code / 3_i32.pow(i) % 3 - 1).collect();
        let mut expected = values.clone();
        expected.sort_unstable();
        check(&values, &expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn insert_at_head_tail_and_between_equal_values() {
    check(&[0, -5, 0, -1, 8, 6, 0], &[-5, -1, 0, 0, 0, 6, 8]);
    check(
        &[5000, -5000, 5000, -5000, 5000, -5000],
        &[-5000, -5000, -5000, 5000, 5000, 5000],
    );
    let descending: Vec<_> = (1..=5000).rev().collect();
    list_support::assert_list(
        Solution::insertion_sort_list(list(&descending)),
        &(1..=5000).collect::<Vec<_>>(),
    );
}
