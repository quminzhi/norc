struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn frequency_matters() {
    assert!(!Solution::can_construct("a".to_owned(), "b".to_owned()));
    assert!(!Solution::can_construct("aa".to_owned(), "ab".to_owned()));
    assert!(Solution::can_construct("aa".to_owned(), "aab".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn order_and_surplus() {
    assert!(Solution::can_construct("az".to_owned(), "za".to_owned()));
    assert!(Solution::can_construct(
        "book".to_owned(),
        "koobextra".to_owned()
    ));
    assert!(!Solution::can_construct("abc".to_owned(), "ab".to_owned()));
    assert!(!Solution::can_construct("abc".to_owned(), "aac".to_owned()));
}
