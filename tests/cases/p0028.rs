struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0028")]
fn first_match_including_overlaps() {
    assert_eq!(
        Solution::str_str("sadbutsad".to_owned(), "sad".to_owned()),
        0
    );
    assert_eq!(
        Solution::str_str("mississippi".to_owned(), "issip".to_owned()),
        4
    );
    assert_eq!(Solution::str_str("aaaaab".to_owned(), "aaab".to_owned()), 2);
    assert_eq!(Solution::str_str("abc".to_owned(), "bc".to_owned()), 1);
    assert_eq!(Solution::str_str("abc".to_owned(), "abc".to_owned()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0028")]
fn absent_patterns() {
    assert_eq!(
        Solution::str_str("leetcode".to_owned(), "leeto".to_owned()),
        -1
    );
    assert_eq!(Solution::str_str("a".to_owned(), "ab".to_owned()), -1);
    assert_eq!(Solution::str_str("aaaa".to_owned(), "b".to_owned()), -1);
    assert_eq!(Solution::str_str("abcde".to_owned(), "ace".to_owned()), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0028")]
fn overlapping_prefixes_and_late_matches() {
    for (text, pattern, pos) in [
        ("aaa", "aa", 0),
        ("ababababac", "ababac", 4),
        ("aabaabaaf", "aabaaf", 3),
        ("mississippi", "issi", 1),
        ("bab", "b", 0),
        ("xyz", "z", 2),
        ("ababab", "ababc", -1),
    ] {
        assert_eq!(Solution::str_str(text.into(), pattern.into()), pos);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0028")]
fn maximum_length_text_with_repeated_prefixes() {
    let text = "a".repeat(9_999) + "z";
    assert_eq!(Solution::str_str(text.clone(), text.clone()), 0);
    assert_eq!(Solution::str_str(text.clone(), "a".repeat(63) + "z"), 9_936);
    assert_eq!(Solution::str_str(text, "a".repeat(10_000)), -1);
}
