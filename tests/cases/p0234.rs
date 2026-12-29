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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0234")]
fn middle_digit_is_ignored_only_for_odd_lengths() {
    for (digits, expected) in [
        (vec![0, 9, 0], true),
        (vec![0, 9, 9], false),
        (vec![9, 0, 0, 0, 9], true),
        (vec![9, 0, 8, 9, 9], false),
        (vec![1, 2, 3, 3, 2, 1], true),
        (vec![1, 2, 3, 4, 2, 1], false),
    ] {
        assert_eq!(
            Solution::is_palindrome(list(&digits)),
            expected,
            "{digits:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0234")]
fn maximum_length_with_late_mismatches() {
    let mut digits = vec![0; 100000];
    assert!(Solution::is_palindrome(list(&digits)));
    for index in [0, 49999, 99999] {
        digits[index] = 9;
        assert!(
            !Solution::is_palindrome(list(&digits)),
            "changed digit {index}"
        );
        digits[index] = 0;
    }
}
