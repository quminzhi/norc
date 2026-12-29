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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0392")]
fn repeated_letters_must_use_new_positions() {
    for (needle, haystack, ok) in [
        ("aaaa", "aaabaa", true),
        ("aba", "aabb", false),
        ("abc", "cbaabc", true),
        ("bbab", "abbba", false),
        ("z", "zzzz", true),
    ] {
        assert_eq!(
            Solution::is_subsequence(needle.into(), haystack.into()),
            ok,
            "{needle} in {haystack}"
        );
    }
    assert!(Solution::is_subsequence(
        "az".into(),
        format!("a{}z", "b".repeat(9998))
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0392")]
fn compare_with_every_deletion_mask() {
    for text in ["ba", "aabba", "ababb", "babaaba"] {
        let choices: std::collections::BTreeSet<String> = (0..1 << text.len())
            .map(|mask| {
                text.chars()
                    .enumerate()
                    .filter_map(|(i, c)| (mask & (1 << i) != 0).then_some(c))
                    .collect()
            })
            .collect();
        for code in 1..128 {
            // Skip the leading 1 so shorter strings and the empty string are included.
            let query: String = format!("{code:b}")
                .chars()
                .skip(1)
                .map(|c| if c == '1' { 'a' } else { 'b' })
                .collect();
            assert_eq!(
                Solution::is_subsequence(query.clone(), text.into()),
                choices.contains(&query),
                "{query} in {text}"
            );
        }
    }
}
