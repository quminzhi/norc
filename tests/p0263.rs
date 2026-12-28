// 263. Ugly Number (Easy)
// https://leetcode.com/problems/ugly-number/
//
// Decide whether n is positive and has no prime divisor outside {2,3,5}. The value 1
// qualifies because it has no prime divisors. Input n is a signed 32-bit integer.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_ugly(n: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0263.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn factors() {
    assert!(Solution::is_ugly(1));
    assert!(Solution::is_ugly(6));
    assert!(!Solution::is_ugly(14));
    assert!(Solution::is_ugly(25));
    assert!(!Solution::is_ugly(49));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn limits() {
    assert!(!Solution::is_ugly(0));
    assert!(!Solution::is_ugly(-6));
    assert!(!Solution::is_ugly(-2147483648));
    assert!(Solution::is_ugly(1073741824));
    assert!(!Solution::is_ugly(2147483647));
}
