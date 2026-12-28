struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn rearrangement() {
    assert!(!Solution::can_permute_palindrome("code".to_owned()));
    assert!(Solution::can_permute_palindrome("aab".to_owned()));
    assert!(Solution::can_permute_palindrome("carerac".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn odd_counts() {
    assert!(Solution::can_permute_palindrome("a".to_owned()));
    assert!(Solution::can_permute_palindrome("aabbcc".to_owned()));
    assert!(!Solution::can_permute_palindrome("abcbaaz".to_owned()));
    assert!(!Solution::can_permute_palindrome("aaabbb".to_owned()));
}
