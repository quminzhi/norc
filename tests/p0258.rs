// 258. Add Digits (Easy)
// https://leetcode.com/problems/add-digits/
//
// Repeatedly replace a nonnegative 32-bit integer by the sum of its decimal digits until a
// single digit remains. Return that digit. Try constant time without loops or recursion.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn add_digits(num: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0258.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0258")]
fn single_digits() {
    assert_eq!(Solution::add_digits(0), 0);
    assert_eq!(Solution::add_digits(1), 1);
    assert_eq!(Solution::add_digits(9), 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0258")]
fn multiple_rounds() {
    assert_eq!(Solution::add_digits(38), 2);
    assert_eq!(Solution::add_digits(99), 9);
    assert_eq!(Solution::add_digits(100), 1);
    assert_eq!(Solution::add_digits(999999999), 9);
    assert_eq!(Solution::add_digits(i32::MAX), 1);
}
