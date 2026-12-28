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
