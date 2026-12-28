struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn consistent_mapping() {
    assert!(Solution::is_isomorphic("egg".to_owned(), "add".to_owned()));
    assert!(Solution::is_isomorphic(
        "paper".to_owned(),
        "title".to_owned()
    ));
    assert!(Solution::is_isomorphic("abc".to_owned(), "abc".to_owned()));
    assert!(Solution::is_isomorphic("A!A".to_owned(), "1 1".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn inconsistent_in_either_direction() {
    assert!(!Solution::is_isomorphic("foo".to_owned(), "bar".to_owned()));
    assert!(!Solution::is_isomorphic("ab".to_owned(), "aa".to_owned()));
    assert!(!Solution::is_isomorphic("aa".to_owned(), "ab".to_owned()));
    assert!(!Solution::is_isomorphic(
        "badc".to_owned(),
        "baba".to_owned()
    ));
}
