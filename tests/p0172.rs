// 172. Factorial Trailing Zeroes (Medium)
// https://leetcode.com/problems/factorial-trailing-zeroes/
//
// Count the zero digits at the right end of the base-ten representation of n factorial. By
// definition, 0! equals 1. Return just the number of trailing zeros. The integer n lies
// between 0 and 10,000. As a follow-up, try to use logarithmic time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn trailing_zeroes(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0172.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn small_factorials() {
    assert_eq!(Solution::trailing_zeroes(0), 0);
    assert_eq!(Solution::trailing_zeroes(1), 0);
    assert_eq!(Solution::trailing_zeroes(3), 0);
    assert_eq!(Solution::trailing_zeroes(5), 1);
    assert_eq!(Solution::trailing_zeroes(10), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn crossing_powers_of_five() {
    assert_eq!(Solution::trailing_zeroes(24), 4);
    assert_eq!(Solution::trailing_zeroes(25), 6);
    assert_eq!(Solution::trailing_zeroes(26), 6);
    assert_eq!(Solution::trailing_zeroes(124), 28);
    assert_eq!(Solution::trailing_zeroes(125), 31);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0172")]
fn larger_inputs() {
    assert_eq!(Solution::trailing_zeroes(100), 24);
    assert_eq!(Solution::trailing_zeroes(625), 156);
    assert_eq!(Solution::trailing_zeroes(10000), 2499);
}
