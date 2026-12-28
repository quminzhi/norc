// 318. Maximum Product of Word Lengths (Medium)
// https://leetcode.com/problems/maximum-product-of-word-lengths/
//
// Pick two different words whose sets of lowercase English letters are disjoint. Return the
// largest product of their lengths, or zero if every pair shares a letter. There are 2 to
// 1000 nonempty words, each up to 1000 characters long.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_product(words: Vec<String>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0318.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0318")]
fn disjoint_pairs() {
    assert_eq!(
        Solution::max_product(vec![
            "abcw".to_owned(),
            "baz".to_owned(),
            "foo".to_owned(),
            "bar".to_owned(),
            "xtfn".to_owned(),
            "abcdef".to_owned()
        ]),
        16
    );
    assert_eq!(
        Solution::max_product(vec![
            "a".to_owned(),
            "ab".to_owned(),
            "abc".to_owned(),
            "d".to_owned(),
            "cd".to_owned(),
            "bcd".to_owned(),
            "abcd".to_owned()
        ]),
        4
    );
    assert_eq!(
        Solution::max_product(vec!["aaaa".to_owned(), "bbbbb".to_owned()]),
        20
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0318")]
fn overlap_and_repetition() {
    assert_eq!(
        Solution::max_product(vec!["a".to_owned(), "aa".to_owned(), "aaa".to_owned()]),
        0
    );
    assert_eq!(
        Solution::max_product(vec!["ab".to_owned(), "bc".to_owned(), "ca".to_owned()]),
        0
    );
    assert_eq!(
        Solution::max_product(vec![
            "xyz".to_owned(),
            "xyz".to_owned(),
            "xx".to_owned(),
            "yy".to_owned()
        ]),
        4
    );
    assert_eq!(
        Solution::max_product(vec!["z".to_owned(), "a".to_owned()]),
        1
    );
}
