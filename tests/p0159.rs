// 159. Longest Substring with At Most Two Distinct Characters (Medium)
// https://leetcode.com/problems/longest-substring-with-at-most-two-distinct-characters/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Return the length of the longest contiguous substring in which at most two different
// characters occur. Occurrence counts are unrestricted. Uppercase and lowercase letters count
// as different characters. The input contains between 1 and 100,000 English letters.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn length_of_longest_substring_two_distinct(s: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0159.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn longest_region_can_be_internal() {
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("eceba".into()),
        3
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("ccaabbb".into()),
        5
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("xabbaay".into()),
        5
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("abaccc".into()),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn one_or_two_distinct_letters() {
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("a".into()),
        1
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("aaaa".into()),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("aBaBaB".into()),
        6
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn case_and_repeated_boundaries() {
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("aABa".into()),
        2
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("abcabcabc".into()),
        2
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("abacccbb".into()),
        5
    );
}
