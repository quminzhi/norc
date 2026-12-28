// 395. Longest Substring with At Least K Repeating Characters (Medium)
// https://leetcode.com/problems/longest-substring-with-at-least-k-repeating-characters/
//
// Find the maximum length of a contiguous substring in which every letter present occurs at
// least k times. The input is lowercase English text and k is positive. If no nonempty
// substring qualifies, return zero.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn longest_substring(s: String, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0395.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn split_or_keep() {
    assert_eq!(Solution::longest_substring("aaabb".to_owned(), 3), 3);
    assert_eq!(Solution::longest_substring("ababbc".to_owned(), 2), 5);
    assert_eq!(Solution::longest_substring("abcabc".to_owned(), 2), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn bounds() {
    assert_eq!(Solution::longest_substring("a".to_owned(), 2), 0);
    assert_eq!(Solution::longest_substring("xyz".to_owned(), 1), 3);
    assert_eq!(Solution::longest_substring("abacb".to_owned(), 2), 0);
    assert_eq!(Solution::longest_substring("baaabcbcccc".to_owned(), 3), 11);
    assert_eq!(Solution::longest_substring("baaabcccc".to_owned(), 3), 4);
}
