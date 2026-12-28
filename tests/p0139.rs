// 139. Word Break (Medium)
// https://leetcode.com/problems/word-break/
//
// Decide whether a nonempty string can be split into one or more dictionary words. The pieces
// must cover the entire string in order and each word may be reused. All strings contain
// lowercase English letters. The input has at most 300 letters and the dictionary contains 1
// to 1,000 distinct words, each 1 to 20 letters long.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0139.rs");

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
