// 125. Valid Palindrome (Easy)
// https://leetcode.com/problems/valid-palindrome/
//
// Read the string forward and backward, ignoring every character except ASCII letters and
// digits and treating uppercase and lowercase letters alike. Return true when the two
// readings match. An empty reading counts as a palindrome. The input contains 1 to 200,000
// printable ASCII characters.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0125.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn mixed_case_and_punctuation() {
    assert!(Solution::is_palindrome(
        "A man, a plan, a canal: Panama".into()
    ));
    assert!(!Solution::is_palindrome("race a car".into()));
    assert!(Solution::is_palindrome("No 'x' in Nixon!".into()));
    assert!(Solution::is_palindrome("ab_a".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn digits_are_significant() {
    assert!(!Solution::is_palindrome("0P".into()));
    assert!(Solution::is_palindrome("1a2a1".into()));
    assert!(!Solution::is_palindrome("9,0#1".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn short_or_empty_reading() {
    assert!(Solution::is_palindrome(" ".into()));
    assert!(Solution::is_palindrome("!!!".into()));
    assert!(Solution::is_palindrome("a".into()));
    assert!(!Solution::is_palindrome("aB".into()));
}
