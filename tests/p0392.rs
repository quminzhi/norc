// 392. Is Subsequence (Easy)
// https://leetcode.com/problems/is-subsequence/
//
// Decide whether deleting zero or more characters from t without changing the order of the
// rest can produce s. Both strings consist of lowercase English letters and either may be
// empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_subsequence(s: String, t: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0392.rs");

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
