// 266. Palindrome Permutation (Easy)
// https://leetcode.com/problems/palindrome-permutation/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Determine whether the letters of a nonempty lowercase English string can be reordered into
// a palindrome. Each occurrence must be used exactly once.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_permute_palindrome(s: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0266.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn rearrangement() {
    assert!(!Solution::can_permute_palindrome("code".to_owned()));
    assert!(Solution::can_permute_palindrome("aab".to_owned()));
    assert!(Solution::can_permute_palindrome("carerac".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn odd_counts() {
    assert!(Solution::can_permute_palindrome("a".to_owned()));
    assert!(Solution::can_permute_palindrome("aabbcc".to_owned()));
    assert!(!Solution::can_permute_palindrome("abcbaaz".to_owned()));
    assert!(!Solution::can_permute_palindrome("aaabbb".to_owned()));
}
