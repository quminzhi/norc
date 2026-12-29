struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0139")]
fn reuse_and_alternatives() {
    assert!(Solution::word_break(
        "leetcode".into(),
        vec!["leet".into(), "code".into()]
    ));
    assert!(Solution::word_break(
        "applepenapple".into(),
        vec!["apple".into(), "pen".into()]
    ));
    assert!(Solution::word_break(
        "aaaaaaa".into(),
        vec!["aaa".into(), "aaaa".into()]
    ));
    assert!(Solution::word_break(
        "cars".into(),
        vec!["car".into(), "ca".into(), "rs".into()]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0139")]
fn unmatched_fragments() {
    assert!(!Solution::word_break(
        "catsandog".into(),
        vec![
            "cats".into(),
            "dog".into(),
            "sand".into(),
            "and".into(),
            "cat".into()
        ]
    ));
    assert!(!Solution::word_break(
        "baaaa".into(),
        vec!["a".into(), "aa".into()]
    ));
    assert!(!Solution::word_break(
        "aaaaaaaaaaaab".into(),
        vec!["aa".into(), "a".into(), "aaa".into()]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0139")]
fn whole_string_or_one_letter() {
    assert!(Solution::word_break("a".into(), vec!["a".into()]));
    assert!(!Solution::word_break("b".into(), vec!["a".into()]));
    assert!(Solution::word_break(
        "rust".into(),
        vec!["rust".into(), "us".into()]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0139")]
fn ambiguous_prefixes_and_unreachable_suffixes() {
    for (s, dict, expected) in [
        ("ababa", vec!["a", "baba", "abb"], true),
        ("abcde", vec!["a", "ab", "bc", "cde"], true),
        ("abcde", vec!["ab", "bcd", "de"], false),
        ("aaaaaa", vec!["aaaa", "aaa"], true),
        ("abbba", vec!["ab", "ba", "aa"], false),
        ("leetcodex", vec!["leet", "code", "ex", "x"], true),
    ] {
        let words = dict.into_iter().map(String::from).collect();
        assert_eq!(Solution::word_break(s.into(), words), expected, "{s}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0139")]
fn dictionary_words_of_length_twenty_at_the_limit() {
    let word = "abcdefghijklmnopqrst";
    for n in [1, 2, 15] {
        let s = word.repeat(n);
        assert!(Solution::word_break(s.clone(), vec![word.into()]));
        assert!(!Solution::word_break(s[1..].into(), vec![word.into()]));
        assert!(!Solution::word_break(
            s[..s.len() - 1].into(),
            vec![word.into()]
        ));
    }
}
