// 345. Reverse Vowels of a String (Easy)
// https://leetcode.com/problems/reverse-vowels-of-a-string/
//
// Reverse only the vowels in an ASCII string. The vowels are a, e, i, o and u in either case.
// Move each vowel together with its original case and leave all other positions unchanged.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn reverse_vowels(s: String) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0345.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0345")]
fn mixed_case_and_punctuation() {
    assert_eq!(Solution::reverse_vowels("IceCreAm".to_owned()), "AceCreIm");
    assert_eq!(Solution::reverse_vowels("leetcode".to_owned()), "leotcede");
    assert_eq!(Solution::reverse_vowels("a,E!".to_owned()), "E,a!");
    assert_eq!(Solution::reverse_vowels("Aa".to_owned()), "aA");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0345")]
fn few_or_all_vowels() {
    assert_eq!(Solution::reverse_vowels("x".to_owned()), "x");
    assert_eq!(Solution::reverse_vowels("rhythm".to_owned()), "rhythm");
    assert_eq!(Solution::reverse_vowels("a".to_owned()), "a");
    assert_eq!(Solution::reverse_vowels("aeiou".to_owned()), "uoiea");
}
