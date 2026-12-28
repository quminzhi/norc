struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0290")]
fn consistent_mapping() {
    assert!(Solution::word_pattern(
        "abba".to_owned(),
        "dog cat cat dog".to_owned()
    ));
    assert!(!Solution::word_pattern(
        "abba".to_owned(),
        "dog cat cat fish".to_owned()
    ));
    assert!(!Solution::word_pattern(
        "aaaa".to_owned(),
        "dog cat cat dog".to_owned()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0290")]
fn injective_and_exact_length() {
    assert!(!Solution::word_pattern(
        "abba".to_owned(),
        "dog dog dog dog".to_owned()
    ));
    assert!(!Solution::word_pattern("ab".to_owned(), "a b c".to_owned()));
    assert!(!Solution::word_pattern("aa".to_owned(), "cat".to_owned()));
    assert!(Solution::word_pattern("a".to_owned(), "cat".to_owned()));
}
