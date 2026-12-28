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
