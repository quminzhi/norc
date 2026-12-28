// 371. Sum of Two Integers (Medium)
// https://leetcode.com/problems/sum-of-two-integers/
//
// Return the sum of two signed integers without using the arithmetic addition or subtraction
// operators. Both arguments lie in [-1000, 1000].

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn get_sum(a: i32, b: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0371.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn carry_chains() {
    assert_eq!(Solution::get_sum(1, 2), 3);
    assert_eq!(Solution::get_sum(7, 1), 8);
    assert_eq!(Solution::get_sum(511, 1), 512);
    assert_eq!(Solution::get_sum(1000, 1000), 2000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn mixed_signs_and_zero() {
    assert_eq!(Solution::get_sum(-3, -8), -11);
    assert_eq!(Solution::get_sum(-7, 7), 0);
    assert_eq!(Solution::get_sum(0, 0), 0);
    assert_eq!(Solution::get_sum(0, -64), -64);
    assert_eq!(Solution::get_sum(-1000, 999), -1);
}
