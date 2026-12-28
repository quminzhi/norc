// 202. Happy Number (Easy)
// https://leetcode.com/problems/happy-number/
//
// Starting with a positive 32-bit integer, repeatedly replace the number by the sum of the
// squares of its decimal digits. Return true if the sequence ever reaches 1. A repeated state
// traps the sequence in a cycle.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_happy(n: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0202.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn reach_one() {
    assert!(Solution::is_happy(1));
    assert!(Solution::is_happy(19));
    assert!(Solution::is_happy(7));
    assert!(Solution::is_happy(1000000000));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn cycles() {
    assert!(!Solution::is_happy(2));
    assert!(!Solution::is_happy(4));
    assert!(!Solution::is_happy(20));
    assert!(!Solution::is_happy(i32::MAX));
}
