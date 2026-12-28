struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0392")]
fn order_matters() {
    assert!(Solution::is_subsequence(
        "abc".to_owned(),
        "ahbgdc".to_owned()
    ));
    assert!(!Solution::is_subsequence(
        "axc".to_owned(),
        "ahbgdc".to_owned()
    ));
    assert!(!Solution::is_subsequence(
        "ace".to_owned(),
        "aec".to_owned()
    ));
    assert!(!Solution::is_subsequence("aaa".to_owned(), "aa".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0392")]
fn empty_and_exact() {
    assert!(Solution::is_subsequence("".to_owned(), "".to_owned()));
    assert!(Solution::is_subsequence("".to_owned(), "abc".to_owned()));
    assert!(!Solution::is_subsequence("x".to_owned(), "".to_owned()));
    assert!(Solution::is_subsequence("abc".to_owned(), "abc".to_owned()));
}
