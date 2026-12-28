// 3. Longest Substring Without Repeating Characters (Medium)
// https://leetcode.com/problems/longest-substring-without-repeating-characters/
//
// Find the length of the longest contiguous substring in which every character appears once.
// The string can be empty or contain up to 50,000 English letters, digits, symbols and
// spaces. Matching is case-sensitive.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0003.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn contiguous_substrings() {
    assert_eq!(
        Solution::length_of_longest_substring("abcabcbb".to_owned()),
        3
    );
    assert_eq!(Solution::length_of_longest_substring("bbbbb".to_owned()), 1);
    assert_eq!(
        Solution::length_of_longest_substring("pwwkew".to_owned()),
        3
    );
    assert_eq!(Solution::length_of_longest_substring("dvdf".to_owned()), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn overlapping_repeats() {
    assert_eq!(Solution::length_of_longest_substring("abba".to_owned()), 2);
    assert_eq!(
        Solution::length_of_longest_substring("tmmzuxt".to_owned()),
        5
    );
    assert_eq!(
        Solution::length_of_longest_substring("abcadbea".to_owned()),
        5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn empty_and_nonletters() {
    assert_eq!(Solution::length_of_longest_substring("".to_owned()), 0);
    assert_eq!(Solution::length_of_longest_substring(" ".to_owned()), 1);
    assert_eq!(
        Solution::length_of_longest_substring("aA1 ?a".to_owned()),
        5
    );
    assert_eq!(Solution::length_of_longest_substring("  ".to_owned()), 1);
}
