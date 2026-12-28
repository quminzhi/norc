// 342. Power of Four (Easy)
// https://leetcode.com/problems/power-of-four/
//
// Return true if the signed 32-bit integer n equals four raised to a nonnegative integer
// power. One is valid.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_power_of_four(n: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0342.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn powers() {
    assert!(Solution::is_power_of_four(1));
    assert!(Solution::is_power_of_four(4));
    assert!(Solution::is_power_of_four(16));
    assert!(Solution::is_power_of_four(1073741824));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn reject_nonpowers() {
    assert!(!Solution::is_power_of_four(0));
    assert!(!Solution::is_power_of_four(-4));
    assert!(!Solution::is_power_of_four(8));
    assert!(!Solution::is_power_of_four(12));
    assert!(!Solution::is_power_of_four(i32::MAX));
}
