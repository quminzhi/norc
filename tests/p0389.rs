// 389. Find the Difference (Easy)
// https://leetcode.com/problems/find-the-difference/
//
// The string t is a permutation of the lowercase English string s with one extra letter
// inserted. Find that extra letter, which may already appear in s. The original string may be
// empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_the_difference(s: String, t: String) -> char {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0389.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn inserted_letter() {
    assert_eq!(
        Solution::find_the_difference("abcd".to_owned(), "abcde".to_owned()),
        'e'
    );
    assert_eq!(
        Solution::find_the_difference("".to_owned(), "y".to_owned()),
        'y'
    );
    assert_eq!(
        Solution::find_the_difference("abc".to_owned(), "zcba".to_owned()),
        'z'
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn repeated_letters() {
    assert_eq!(
        Solution::find_the_difference("a".to_owned(), "aa".to_owned()),
        'a'
    );
    assert_eq!(
        Solution::find_the_difference("abac".to_owned(), "baaca".to_owned()),
        'a'
    );
    assert_eq!(
        Solution::find_the_difference("aaaa".to_owned(), "aabaa".to_owned()),
        'b'
    );
}
