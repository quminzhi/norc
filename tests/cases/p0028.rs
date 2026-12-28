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
