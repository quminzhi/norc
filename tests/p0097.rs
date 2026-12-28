// 97. Interleaving String (Medium)
// https://leetcode.com/problems/interleaving-string/
//
// The three inputs are strings of lowercase English letters, possibly empty. Can s3 be built
// using every character from s1 and s2 exactly once while preserving each source's internal
// order? At each position choose the next unused character of either source.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_interleave(s1: String, s2: String, s3: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0097.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn ambiguous_prefixes() {
    assert!(Solution::is_interleave(
        "aabcc".into(),
        "dbbca".into(),
        "aadbbcbcac".into()
    ));
    assert!(!Solution::is_interleave(
        "aabcc".into(),
        "dbbca".into(),
        "aadbbbaccc".into()
    ));
    assert!(Solution::is_interleave(
        "aa".into(),
        "ab".into(),
        "abaa".into()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn empty_sources() {
    assert!(Solution::is_interleave("".into(), "".into(), "".into()));
    assert!(Solution::is_interleave(
        "".into(),
        "abc".into(),
        "abc".into()
    ));
    assert!(!Solution::is_interleave(
        "abc".into(),
        "".into(),
        "acb".into()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn length_and_relative_order() {
    assert!(!Solution::is_interleave("a".into(), "b".into(), "a".into()));
    assert!(!Solution::is_interleave(
        "a".into(),
        "b".into(),
        "abc".into()
    ));
    assert!(Solution::is_interleave(
        "ab".into(),
        "cd".into(),
        "acdb".into()
    ));
    assert!(!Solution::is_interleave(
        "ab".into(),
        "cd".into(),
        "adbc".into()
    ));
}
