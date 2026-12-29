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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0014")]
fn later_strings_shorten_the_candidate() {
    for (words, expected) in [
        (vec!["interview", "interface", "inter", "int"], "int"),
        (vec!["abc", "abc", "abd", "abc"], "ab"),
        (vec!["ab", "ab", "ba"], ""),
        (vec!["", "abc", "abd"], ""),
        (vec!["north", "north", ""], ""),
        (vec!["abac", "ab", "abac"], "ab"),
    ] {
        assert_eq!(
            Solution::longest_common_prefix(words.into_iter().map(String::from).collect()),
            expected
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0014")]
fn maximum_input_size_and_late_mismatch() {
    let mut words = vec!["z".repeat(200); 200];
    assert_eq!(
        Solution::longest_common_prefix(words.clone()),
        "z".repeat(200)
    );
    words[199].replace_range(199.., "a");
    assert_eq!(Solution::longest_common_prefix(words), "z".repeat(199));
}
