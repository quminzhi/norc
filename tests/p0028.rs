// 28. Find the Index of the First Occurrence in a String (Easy)
// https://leetcode.com/problems/find-the-index-of-the-first-occurrence-in-a-string/
//
// Find the first occurrence of needle as a contiguous substring of haystack. Return its
// zero-based starting position, or -1 if it does not occur. Both strings consist of 1 to
// 10,000 lowercase English letters.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn str_str(haystack: String, needle: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0028.rs");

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
