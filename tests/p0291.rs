// 291. Word Pattern II (Medium)
// https://leetcode.com/problems/word-pattern-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Assign distinct nonempty substrings to distinct pattern letters so that substituting them
// and concatenating in order yields s exactly. Repeated letters must reuse their assignment.
// Both inputs consist of 1 to 20 lowercase English letters. Return whether such an assignment
// exists.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn word_pattern_match(pattern: String, s: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0291.rs");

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
