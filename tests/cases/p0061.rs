struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

fn check(values: Vec<i32>, k: i32, expected: Vec<i32>) {
    let result = Solution::rotate_right(list(&values), k);
    assert_eq!(result, list(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn examples() {
    check(vec![1, 2, 3, 4, 5], 2, vec![4, 5, 1, 2, 3]);
    check(vec![0, 1, 2], 4, vec![2, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn no_change() {
    check(vec![], 3, vec![]);
    check(vec![8], 10, vec![8]);
    check(vec![2, 4], 0, vec![2, 4]);
    check(vec![3, 5, 7], 6, vec![3, 5, 7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn large_steps_and_duplicates() {
    check(vec![1, 2, 3], 2000000000, vec![2, 3, 1]);
    check(vec![-1, 8, 8, 1], 1, vec![1, -1, 8, 8]);
}
