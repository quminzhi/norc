struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn duplicates_in_the_middle() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 2, 3, 3, 4, 4, 5])),
        list(&[1, 2, 5])
    );
    assert_eq!(
        Solution::delete_duplicates(list(&[-2, -1, -1, -1, 0])),
        list(&[-2, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn repeated_values_at_both_ends() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 1, 2, 3, 4, 4])),
        list(&[2, 3])
    );
    assert_eq!(Solution::delete_duplicates(list(&[3, 3, 3])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[1, 1, 2, 2])), list(&[]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn no_duplicates() {
    assert_eq!(Solution::delete_duplicates(list(&[])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[0])), list(&[0]));
    assert_eq!(
        Solution::delete_duplicates(list(&[-1, 0, 1])),
        list(&[-1, 0, 1])
    );
}
