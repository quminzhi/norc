// 316. Remove Duplicate Letters (Medium)
// https://leetcode.com/problems/remove-duplicate-letters/
//
// Delete characters from a nonempty lowercase English string so each distinct letter appears
// exactly once. Preserve the relative order of retained characters. Return the
// lexicographically smallest possible result.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn remove_duplicate_letters(s: String) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0316.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0316")]
fn choices_need_future_occurrences() {
    assert_eq!(
        Solution::remove_duplicate_letters("bcabc".to_owned()),
        "abc".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("cbacdcbc".to_owned()),
        "acdb".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("bbcaac".to_owned()),
        "bac".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("cdadabcc".to_owned()),
        "adbc".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0316")]
fn no_optional_order() {
    assert_eq!(
        Solution::remove_duplicate_letters("z".to_owned()),
        "z".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("aaaa".to_owned()),
        "a".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("zyx".to_owned()),
        "zyx".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("abcabc".to_owned()),
        "abc".to_owned()
    );
}
