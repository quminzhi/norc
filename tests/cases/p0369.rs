struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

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
