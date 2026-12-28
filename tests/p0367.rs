// 367. Valid Perfect Square (Easy)
// https://leetcode.com/problems/valid-perfect-square/
//
// Determine whether the positive 32-bit integer num is the square of an integer. Do not call
// a square-root routine.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_perfect_square(num: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0367.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0367")]
fn squares() {
    assert!(Solution::is_perfect_square(1));
    assert!(Solution::is_perfect_square(16));
    assert!(Solution::is_perfect_square(81));
    assert!(Solution::is_perfect_square(2147395600));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0367")]
fn near_misses() {
    assert!(!Solution::is_perfect_square(2));
    assert!(!Solution::is_perfect_square(14));
    assert!(!Solution::is_perfect_square(80));
    assert!(!Solution::is_perfect_square(2147395601));
    assert!(!Solution::is_perfect_square(i32::MAX));
}
