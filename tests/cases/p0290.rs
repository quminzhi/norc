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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0290")]
fn tokens_can_look_like_pattern_letters() {
    for (pattern, words, expected) in [
        ("aba", "a aa a", true),
        ("abca", "b c a b", true),
        ("abccba", "hi high higher higher high hi", true),
        ("abca", "one two one one", false),
        ("abc", "aa ab aa", false),
        ("abcab", "one two three one three", false),
    ] {
        assert_eq!(
            Solution::word_pattern(pattern.into(), words.into()),
            expected,
            "{pattern}, {words}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0290")]
fn all_binary_assignments_to_five_positions() {
    for left in 0..32 {
        let pattern: String = (0..5)
            .map(|i| if left & (1 << i) == 0 { 'a' } else { 'b' })
            .collect();
        for right in 0..32 {
            let words = (0..5)
                .map(|i| if right & (1 << i) == 0 { "foo" } else { "bar" })
                .collect::<Vec<_>>()
                .join(" ");
            // A bijection either preserves or swaps the two symbols.
            let expected = left == right || left ^ right == 31;
            assert_eq!(
                Solution::word_pattern(pattern.clone(), words.clone()),
                expected,
                "{pattern}, {words}"
            );
        }
    }
}
