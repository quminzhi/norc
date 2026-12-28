// 50. Pow(x, n) (Medium)
// https://leetcode.com/problems/powx-n/
//
// Compute x raised to the signed 32-bit integer power n, including negative exponents. A
// nonzero base raised to zero is 1. Zero is supplied only for positive exponents. Return a
// floating-point approximation. The base is strictly between -100 and 100. The absolute
// value of the mathematical result is at most 10,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn my_pow(x: f64, n: i32) -> f64 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0050.rs");

struct Solution;

fn check(x: f64, n: i32, expected: f64) {
    let actual = Solution::my_pow(x, n);
    let tolerance = 1e-5 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "{x}^{n} returned {actual}, expected {expected}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn positive_powers() {
    check(2.0, 10, 1024.0);
    check(2.1, 3, 9.261);
    check(0.0, 3, 0.0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn zero_and_negative_exponents() {
    check(2.0, -2, 0.25);
    check(-2.0, -3, -0.125);
    check(3.75, 0, 1.0);
    check(-2.0, 4, 16.0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0050")]
fn extreme_exponents() {
    check(-1.0, i32::MIN, 1.0);
    check(-1.0, i32::MAX, -1.0);
    check(2.0, i32::MIN, 0.0);
    check(1.00001, 100000, 2.7182682371922975);
}
