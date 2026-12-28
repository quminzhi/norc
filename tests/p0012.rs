// 12. Integer to Roman (Medium)
// https://leetcode.com/problems/integer-to-roman/
//
// Convert num in 1..=3999 to its canonical Roman numeral. I, V, X, L, C, D and M stand for 1,
// 5, 10, 50, 100, 500 and 1,000. Write place values from largest to smallest using IV, IX,
// XL, XC, CD and CM for 4, 9, 40, 90, 400 and 900. Only I, X, C and M may repeat, at most
// three times in a row.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn int_to_roman(num: i32) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0012.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0012")]
fn single_and_repeated_symbols() {
    assert_eq!(Solution::int_to_roman(1), "I");
    assert_eq!(Solution::int_to_roman(3), "III");
    assert_eq!(Solution::int_to_roman(58), "LVIII");
    assert_eq!(Solution::int_to_roman(2024), "MMXXIV");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0012")]
fn subtractive_pairs() {
    assert_eq!(Solution::int_to_roman(4), "IV");
    assert_eq!(Solution::int_to_roman(9), "IX");
    assert_eq!(Solution::int_to_roman(44), "XLIV");
    assert_eq!(Solution::int_to_roman(90), "XC");
    assert_eq!(Solution::int_to_roman(400), "CD");
    assert_eq!(Solution::int_to_roman(900), "CM");
    assert_eq!(Solution::int_to_roman(1994), "MCMXCIV");
    assert_eq!(Solution::int_to_roman(3999), "MMMCMXCIX");
}
