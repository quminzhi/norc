// 13. Roman to Integer (Easy)
// https://leetcode.com/problems/roman-to-integer/
//
// Decode a valid Roman numeral representing a number in 1..=3999. I, V, X, L, C, D and M
// stand for 1, 5, 10, 50, 100, 500 and 1,000. Write place values from largest to smallest
// using IV, IX, XL, XC, CD and CM for 4, 9, 40, 90, 400 and 900. Only I, X, C and M may
// repeat, at most three times in a row.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn roman_to_int(s: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0013.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0013")]
fn single_and_repeated_symbols() {
    assert_eq!(Solution::roman_to_int("I".to_owned()), 1);
    assert_eq!(Solution::roman_to_int("III".to_owned()), 3);
    assert_eq!(Solution::roman_to_int("LVIII".to_owned()), 58);
    assert_eq!(Solution::roman_to_int("MMXXIV".to_owned()), 2024);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0013")]
fn subtractive_pairs() {
    assert_eq!(Solution::roman_to_int("IV".to_owned()), 4);
    assert_eq!(Solution::roman_to_int("IX".to_owned()), 9);
    assert_eq!(Solution::roman_to_int("XLIV".to_owned()), 44);
    assert_eq!(Solution::roman_to_int("XC".to_owned()), 90);
    assert_eq!(Solution::roman_to_int("CD".to_owned()), 400);
    assert_eq!(Solution::roman_to_int("CM".to_owned()), 900);
    assert_eq!(Solution::roman_to_int("MCMXCIV".to_owned()), 1994);
    assert_eq!(Solution::roman_to_int("MMMCMXCIX".to_owned()), 3999);
}
