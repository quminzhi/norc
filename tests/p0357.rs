// 357. Count Numbers with Unique Digits (Medium)
// https://leetcode.com/problems/count-numbers-with-unique-digits/
//
// Count the integers x such that 0 <= x < 10^n and no decimal digit occurs twice in x.
// Leading zeros are not part of a number, and zero itself is counted. Here n is between 0 and
// 8.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_numbers_with_unique_digits(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0357.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0357")]
fn zero_and_short_lengths() {
    assert_eq!(Solution::count_numbers_with_unique_digits(0), 1);
    assert_eq!(Solution::count_numbers_with_unique_digits(1), 10);
    assert_eq!(Solution::count_numbers_with_unique_digits(2), 91);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0357")]
fn larger_lengths() {
    assert_eq!(Solution::count_numbers_with_unique_digits(3), 739);
    assert_eq!(Solution::count_numbers_with_unique_digits(4), 5275);
    assert_eq!(Solution::count_numbers_with_unique_digits(8), 2345851);
}
