// 201. Bitwise AND of Numbers Range (Medium)
// https://leetcode.com/problems/bitwise-and-of-numbers-range/
//
// Find the bitwise AND of all integers from left through right, including both endpoints. The
// bounds satisfy 0 <= left <= right <= 2^31 - 1.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn range_bitwise_and(left: i32, right: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0201.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn overlapping_bits() {
    assert_eq!(Solution::range_bitwise_and(5, 7), 4);
    assert_eq!(Solution::range_bitwise_and(12, 15), 12);
    assert_eq!(Solution::range_bitwise_and(26, 30), 24);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn zero_and_equal_endpoints() {
    assert_eq!(Solution::range_bitwise_and(0, 0), 0);
    assert_eq!(Solution::range_bitwise_and(7, 7), 7);
    assert_eq!(Solution::range_bitwise_and(1, i32::MAX), 0);
    assert_eq!(Solution::range_bitwise_and(i32::MAX, i32::MAX), i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn power_of_two_boundaries() {
    assert_eq!(Solution::range_bitwise_and(7, 8), 0);
    assert_eq!(Solution::range_bitwise_and(8, 9), 8);
    assert_eq!(
        Solution::range_bitwise_and(1073741824, i32::MAX),
        1073741824
    );
}
