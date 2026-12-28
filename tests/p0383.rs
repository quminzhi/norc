// 383. Ransom Note (Easy)
// https://leetcode.com/problems/ransom-note/
//
// Decide whether the letters of magazine suffice to build ransom_note. Both strings contain
// lowercase English letters, and each magazine position can be used once.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_construct(ransom_note: String, magazine: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0383.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn frequency_matters() {
    assert!(!Solution::can_construct("a".to_owned(), "b".to_owned()));
    assert!(!Solution::can_construct("aa".to_owned(), "ab".to_owned()));
    assert!(Solution::can_construct("aa".to_owned(), "aab".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn order_and_surplus() {
    assert!(Solution::can_construct("az".to_owned(), "za".to_owned()));
    assert!(Solution::can_construct(
        "book".to_owned(),
        "koobextra".to_owned()
    ));
    assert!(!Solution::can_construct("abc".to_owned(), "ab".to_owned()));
    assert!(!Solution::can_construct("abc".to_owned(), "aac".to_owned()));
}
