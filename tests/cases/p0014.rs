struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0014")]
fn prefixes_of_varying_lengths() {
    assert_eq!(
        Solution::longest_common_prefix(vec![
            "flower".to_owned(),
            "flow".to_owned(),
            "flight".to_owned()
        ]),
        "fl"
    );
    assert_eq!(
        Solution::longest_common_prefix(vec![
            "dog".to_owned(),
            "racecar".to_owned(),
            "car".to_owned()
        ]),
        ""
    );
    assert_eq!(
        Solution::longest_common_prefix(vec!["a".to_owned(), "aa".to_owned()]),
        "a"
    );
    assert_eq!(
        Solution::longest_common_prefix(vec![
            "pre".to_owned(),
            "present".to_owned(),
            "prefix".to_owned()
        ]),
        "pre"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0014")]
fn single_identical_and_empty() {
    assert_eq!(
        Solution::longest_common_prefix(vec!["rust".to_owned()]),
        "rust"
    );
    assert_eq!(
        Solution::longest_common_prefix(vec!["code".to_owned(), "code".to_owned()]),
        "code"
    );
    assert_eq!(
        Solution::longest_common_prefix(vec!["abc".to_owned(), "".to_owned(), "ab".to_owned()]),
        ""
    );
    assert_eq!(Solution::longest_common_prefix(vec!["".to_owned()]), "");
}
