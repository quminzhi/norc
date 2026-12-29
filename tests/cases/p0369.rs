struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[track_caller]
fn check(input: Vec<i32>, expected: Vec<i32>) {
    assert_eq!(Solution::plus_one(list(&input)), list(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0369")]
fn no_extra_digit() {
    check(vec![0], vec![1]);
    check(vec![1, 2, 3], vec![1, 2, 4]);
    check(vec![1, 0, 9, 9], vec![1, 1, 0, 0]);
    check(vec![9, 0, 0], vec![9, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0369")]
fn grow_a_digit() {
    check(vec![9], vec![1, 0]);
    check(vec![9, 9, 9], vec![1, 0, 0, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0369")]
fn carry_stops_at_the_nearest_non_nine() {
    check(vec![8, 9], vec![9, 0]);
    check(vec![9, 8, 9, 9], vec![9, 9, 0, 0]);
    check(vec![9, 0, 9, 9, 9], vec![9, 1, 0, 0, 0]);
    check(vec![1, 9, 9, 8], vec![1, 9, 9, 9]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0369")]
fn carry_beyond_machine_integer_capacity() {
    for n in [20, 64, 100] {
        let mut expected = vec![0; n + 1];
        expected[0] = 1;
        list_support::assert_list(Solution::plus_one(list(&vec![9; n])), &expected);
        let mut digits = vec![9; n];
        digits[0] = 5;
        expected[0] = 6;
        list_support::assert_list(Solution::plus_one(list(&digits)), &expected[..n]);
    }
}
