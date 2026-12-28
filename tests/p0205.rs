// 205. Isomorphic Strings (Easy)
// https://leetcode.com/problems/isomorphic-strings/
//
// Decide whether equal-length ASCII strings s and t are isomorphic. Replacing each distinct
// character of s by one fixed character must produce t. Different source characters must map
// to different targets. Mapping a character to itself is allowed.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_isomorphic(s: String, t: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0205.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn consistent_mapping() {
    assert!(Solution::is_isomorphic("egg".to_owned(), "add".to_owned()));
    assert!(Solution::is_isomorphic(
        "paper".to_owned(),
        "title".to_owned()
    ));
    assert!(Solution::is_isomorphic("abc".to_owned(), "abc".to_owned()));
    assert!(Solution::is_isomorphic("A!A".to_owned(), "1 1".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn inconsistent_in_either_direction() {
    assert!(!Solution::is_isomorphic("foo".to_owned(), "bar".to_owned()));
    assert!(!Solution::is_isomorphic("ab".to_owned(), "aa".to_owned()));
    assert!(!Solution::is_isomorphic("aa".to_owned(), "ab".to_owned()));
    assert!(!Solution::is_isomorphic(
        "badc".to_owned(),
        "baba".to_owned()
    ));
}
