// 372. Super Pow (Medium)
// https://leetcode.com/problems/super-pow/
//
// Compute a raised to the exponent represented by b, modulo 1337. The positive base fits in
// i32 and b contains up to 2,000 decimal digits, most significant first. The exponent is
// positive and has no leading zeroes.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn super_pow(a: i32, b: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0372.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn decimal_digits_and_zero_places() {
    assert_eq!(Solution::super_pow(2, vec![3]), 8);
    assert_eq!(Solution::super_pow(2, vec![1, 0]), 1024);
    assert_eq!(Solution::super_pow(2, vec![1, 0, 0]), 1178);
    assert_eq!(Solution::super_pow(5, vec![3, 0, 2]), 298);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0372")]
fn reduction_and_long_input() {
    assert_eq!(Solution::super_pow(1337, vec![9]), 0);
    assert_eq!(Solution::super_pow(i32::MAX, vec![2, 0, 0]), 1198);
    assert_eq!(Solution::super_pow(1, vec![9; 2000]), 1);
}
