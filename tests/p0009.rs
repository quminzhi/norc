// 9. Palindrome Number (Easy)
// https://leetcode.com/problems/palindrome-number/
//
// Determine whether the ordinary decimal representation of signed 32-bit x reads the same
// forwards and backwards. The minus sign is part of the representation. There are no leading
// zeroes.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0009.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0009")]
fn odd_and_even_lengths() {
    assert!(Solution::is_palindrome(121));
    assert!(Solution::is_palindrome(1221));
    assert!(!Solution::is_palindrome(1231));
    assert!(Solution::is_palindrome(2_147_447_412));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0009")]
fn signs_and_zeroes() {
    assert!(!Solution::is_palindrome(-121));
    assert!(Solution::is_palindrome(0));
    assert!(!Solution::is_palindrome(10));
    assert!(Solution::is_palindrome(1001));
    assert!(!Solution::is_palindrome(i32::MIN));
    assert!(!Solution::is_palindrome(i32::MAX));
}
