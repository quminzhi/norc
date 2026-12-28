// 7. Reverse Integer (Medium)
// https://leetcode.com/problems/reverse-integer/
//
// Reverse the decimal digits of a signed 32-bit integer, keeping the sign. Return zero when
// the reversed value falls outside the signed 32-bit range. Do not rely on any 64-bit integer
// type.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn reverse(x: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0007.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0007")]
fn sign_and_zeroes() {
    assert_eq!(Solution::reverse(123), 321);
    assert_eq!(Solution::reverse(-120), -21);
    assert_eq!(Solution::reverse(0), 0);
    assert_eq!(Solution::reverse(1000), 1);
    assert_eq!(Solution::reverse(-7), -7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0007")]
fn overflow_in_both_directions() {
    assert_eq!(Solution::reverse(1_534_236_469), 0);
    assert_eq!(Solution::reverse(-1_563_847_412), 0);
    assert_eq!(Solution::reverse(i32::MIN), 0);
    assert_eq!(Solution::reverse(i32::MAX), 0);
    assert_eq!(Solution::reverse(1_463_847_412), 2_147_483_641);
    assert_eq!(Solution::reverse(-1_463_847_412), -2_147_483_641);
}
