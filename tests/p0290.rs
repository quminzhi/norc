// 290. Word Pattern (Easy)
// https://leetcode.com/problems/word-pattern/
//
// Match a pattern of lowercase English letters against lowercase words separated by single
// spaces. Each letter must stand for one consistent word, and different letters must stand
// for different words. Match the entire input.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn word_pattern(pattern: String, s: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0290.rs");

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
