struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0234")]
fn palindromes() {
    assert!(Solution::is_palindrome(list(&[8])));
    assert!(Solution::is_palindrome(list(&[3, 3])));
    assert!(Solution::is_palindrome(list(&[1, 2, 2, 1])));
    assert!(Solution::is_palindrome(list(&[1, 2, 3, 2, 1])));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0234")]
fn asymmetry() {
    assert!(!Solution::is_palindrome(list(&[1, 2])));
    assert!(!Solution::is_palindrome(list(&[2, 2, 3, 2])));
    assert!(!Solution::is_palindrome(list(&[1, 2, 2, 0])));
}
