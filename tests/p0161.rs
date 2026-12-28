// 161. One Edit Distance (Medium)
// https://leetcode.com/problems/one-edit-distance/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Return true if changing s into t requires exactly one edit. One edit inserts a character,
// deletes a character, or replaces one character by a different character. Equal strings
// require zero edits and should return false. Each input has at most 10,000 letters or digits
// and may be empty. Comparison is case sensitive.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_one_edit_distance(s: String, t: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0161.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn exactly_one_edit() {
    assert!(!Solution::is_one_edit_distance("".into(), "".into()));
    assert!(!Solution::is_one_edit_distance(
        "same".into(),
        "same".into()
    ));
    assert!(Solution::is_one_edit_distance("a".into(), "A".into()));
    assert!(Solution::is_one_edit_distance("abc".into(), "axc".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn insert_or_delete_at_either_end_or_middle() {
    assert!(Solution::is_one_edit_distance("".into(), "1".into()));
    assert!(Solution::is_one_edit_distance("x".into(), "".into()));
    assert!(Solution::is_one_edit_distance("ab".into(), "cab".into()));
    assert!(Solution::is_one_edit_distance("cab".into(), "ab".into()));
    assert!(Solution::is_one_edit_distance("ab".into(), "acb".into()));
    assert!(Solution::is_one_edit_distance("abcd".into(), "abc".into()));
    assert!(Solution::is_one_edit_distance("abc".into(), "abcd".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn more_than_one_edit() {
    assert!(!Solution::is_one_edit_distance("ab".into(), "ba".into()));
    assert!(!Solution::is_one_edit_distance("abc".into(), "axcd".into()));
    assert!(!Solution::is_one_edit_distance("a".into(), "abc".into()));
    assert!(!Solution::is_one_edit_distance("cab".into(), "dog".into()));
}
