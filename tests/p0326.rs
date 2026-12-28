// 326. Power of Three (Easy)
// https://leetcode.com/problems/power-of-three/
//
// Determine whether the signed 32-bit integer n equals 3 raised to some nonnegative integer
// exponent. One is valid.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_power_of_three(n: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0326.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn powers() {
    assert!(Solution::is_power_of_three(1));
    assert!(Solution::is_power_of_three(3));
    assert!(Solution::is_power_of_three(27));
    assert!(Solution::is_power_of_three(1162261467));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn nonpowers() {
    assert!(!Solution::is_power_of_three(0));
    assert!(!Solution::is_power_of_three(-3));
    assert!(!Solution::is_power_of_three(45));
    assert!(!Solution::is_power_of_three(i32::MAX));
}
