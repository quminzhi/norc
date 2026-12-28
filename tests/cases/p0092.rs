struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn internal_range() {
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3, 4, 5]), 2, 4),
        list(&[1, 4, 3, 2, 5])
    );
    assert_eq!(
        Solution::reverse_between(list(&[-1, 0, 2, 0]), 2, 3),
        list(&[-1, 2, 0, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn touching_endpoints() {
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 1, 2),
        list(&[2, 1, 3])
    );
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 2, 3),
        list(&[1, 3, 2])
    );
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 1, 3),
        list(&[3, 2, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn one_position() {
    assert_eq!(Solution::reverse_between(list(&[5]), 1, 1), list(&[5]));
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 2, 2),
        list(&[1, 2, 3])
    );
}
