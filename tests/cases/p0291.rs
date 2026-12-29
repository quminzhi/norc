struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0291")]
fn matches_with_repetition() {
    assert!(Solution::word_pattern_match(
        "abab".to_owned(),
        "redblueredblue".to_owned()
    ));
    assert!(Solution::word_pattern_match(
        "aaaa".to_owned(),
        "asdasdasdasd".to_owned()
    ));
    assert!(Solution::word_pattern_match(
        "aba".to_owned(),
        "xyx".to_owned()
    ));
    assert!(!Solution::word_pattern_match(
        "aabb".to_owned(),
        "xyzabcxzyabc".to_owned()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0291")]
fn no_empty_or_shared_mapping() {
    assert!(!Solution::word_pattern_match(
        "ab".to_owned(),
        "aa".to_owned()
    ));
    assert!(Solution::word_pattern_match(
        "ab".to_owned(),
        "aaaa".to_owned()
    ));
    assert!(!Solution::word_pattern_match(
        "aaa".to_owned(),
        "aaaa".to_owned()
    ));
    assert!(!Solution::word_pattern_match(
        "abc".to_owned(),
        "xy".to_owned()
    ));
    assert!(Solution::word_pattern_match("a".to_owned(), "x".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0291")]
fn retry_longer_prefixes_after_a_failed_split() {
    for (pattern, text) in [
        ("abba", "redbluebluered"),
        ("abcba", "catdogfishdogcat"),
        ("aaab", "xyxyxyz"),
        ("abab", "abcabc"),
        ("aaaa", "abcdeabcdeabcdeabcde"),
    ] {
        assert!(
            Solution::word_pattern_match(pattern.into(), text.into()),
            "{pattern}, {text}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0291")]
fn injectivity_and_full_consumption_after_backtracking() {
    for (pattern, text) in [
        ("abab", "xxxx"),
        ("aba", "abcdef"),
        ("aaba", "abcabcxyzabd"),
        ("aaaa", "abcdeabcdeabcdeabcdx"),
        ("abc", "aaaaa"),
        ("abca", "abcde"),
    ] {
        assert!(
            !Solution::word_pattern_match(pattern.into(), text.into()),
            "{pattern}, {text}"
        );
    }
}
