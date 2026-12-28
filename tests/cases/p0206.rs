struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0206")]
fn empty_and_short() {
    assert_eq!(Solution::reverse_list(list(&[])), list(&[]));
    assert_eq!(Solution::reverse_list(list(&[9])), list(&[9]));
    assert_eq!(Solution::reverse_list(list(&[1, 2])), list(&[2, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0206")]
fn even_odd_and_duplicates() {
    assert_eq!(
        Solution::reverse_list(list(&[1, 2, 3, 4, 5])),
        list(&[5, 4, 3, 2, 1])
    );
    assert_eq!(
        Solution::reverse_list(list(&[-4, 1, 1, 0])),
        list(&[0, 1, 1, -4])
    );
    assert_eq!(Solution::reverse_list(list(&[3, 3, 3])), list(&[3, 3, 3]));
}
