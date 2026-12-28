// 69. Sqrt(x) (Easy)
// https://leetcode.com/problems/sqrtx/
//
// For a nonnegative signed 32-bit integer x, return the unique nonnegative integer r such
// that r squared <= x < (r + 1) squared. Do not call a built-in square-root or exponentiation
// function. Be careful near the upper input limit.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn my_sqrt(x: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0069.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn zero_and_small_inputs() {
    assert_eq!(Solution::my_sqrt(0), 0);
    assert_eq!(Solution::my_sqrt(1), 1);
    assert_eq!(Solution::my_sqrt(2), 1);
    assert_eq!(Solution::my_sqrt(4), 2);
    assert_eq!(Solution::my_sqrt(8), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn around_perfect_squares() {
    assert_eq!(Solution::my_sqrt(15), 3);
    assert_eq!(Solution::my_sqrt(16), 4);
    assert_eq!(Solution::my_sqrt(17), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0069")]
fn near_the_integer_limit() {
    assert_eq!(Solution::my_sqrt(2147395599), 46339);
    assert_eq!(Solution::my_sqrt(2147395600), 46340);
    assert_eq!(Solution::my_sqrt(i32::MAX), 46340);
}
