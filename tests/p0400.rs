// 400. Nth Digit (Medium)
// https://leetcode.com/problems/nth-digit/
//
// Concatenate the decimal forms of all positive integers in increasing order, starting with
// 123456789101112. Return the digit at one-based position n as an integer, where 1 <= n <=
// 2^31 - 1.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_nth_digit(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0400.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0400")]
fn digit_width_transitions() {
    assert_eq!(Solution::find_nth_digit(1), 1);
    assert_eq!(Solution::find_nth_digit(9), 9);
    assert_eq!(Solution::find_nth_digit(10), 1);
    assert_eq!(Solution::find_nth_digit(11), 0);
    assert_eq!(Solution::find_nth_digit(189), 9);
    assert_eq!(Solution::find_nth_digit(190), 1);
    assert_eq!(Solution::find_nth_digit(192), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0400")]
fn inside_blocks() {
    assert_eq!(Solution::find_nth_digit(15), 2);
    assert_eq!(Solution::find_nth_digit(1000), 3);
    assert_eq!(Solution::find_nth_digit(2147483647), 2);
}
