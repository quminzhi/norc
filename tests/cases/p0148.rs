struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[track_caller]
fn check(values: &[i32], expected: &[i32]) {
    list_support::assert_list(Solution::sort_list(list(values)), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn short_lists() {
    check(&[], &[]);
    check(&[7], &[7]);
    check(&[2, 1], &[1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn mixed_signs_and_duplicates() {
    check(&[4, 2, 1, 3], &[1, 2, 3, 4]);
    check(&[-1, 5, 3, 4, 0], &[-1, 0, 3, 4, 5]);
    check(&[3, -1, 3, 0, -1], &[-1, -1, 0, 3, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn extremes_and_presorted_lists() {
    check(&[9, 9, 9], &[9, 9, 9]);
    check(&[-4, 0, 2, 5], &[-4, 0, 2, 5]);
    check(&[100000, 1, 0, -100000], &[-100000, 0, 1, 100000]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn maximum_length() {
    let expected: Vec<_> = (0..50_000).collect();
    let descending: Vec<_> = expected.iter().copied().rev().collect();
    check(&descending, &expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn every_five_node_list_over_three_values() {
    for code in 0..3_i32.pow(5) {
        let values: Vec<_> = (0..5).map(|i| code / 3_i32.pow(i) % 3 - 1).collect();
        let mut expected = values.clone();
        expected.sort_unstable();
        check(&values, &expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn uneven_final_runs_around_powers_of_two() {
    for n in [7, 8, 9, 15, 16, 17, 255, 256, 257, 4097] {
        let values: Vec<_> = (0..n).map(|i| (i * 31) % 73 - 36).collect();
        let mut expected = values.clone();
        expected.sort_unstable();
        check(&values, &expected);
    }
}
