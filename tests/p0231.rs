// 231. Power of Two (Easy)
// https://leetcode.com/problems/power-of-two/
//
// Given a signed 32-bit integer n, decide whether n equals 2 raised to a nonnegative integer
// exponent. Try to avoid loops and recursion.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0231.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn powers() {
    assert!(Solution::is_power_of_two(1));
    assert!(Solution::is_power_of_two(2));
    assert!(Solution::is_power_of_two(16));
    assert!(Solution::is_power_of_two(1073741824));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn nonpowers() {
    assert!(!Solution::is_power_of_two(0));
    assert!(!Solution::is_power_of_two(i32::MIN));
    assert!(!Solution::is_power_of_two(-2));
    assert!(!Solution::is_power_of_two(3));
    assert!(!Solution::is_power_of_two(i32::MAX));
}
