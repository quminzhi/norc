// 137. Single Number II (Medium)
// https://leetcode.com/problems/single-number-ii/
//
// Return the only integer that occurs exactly once. Every other distinct value occurs exactly
// three times. The input contains 1 to 30,000 integers in the signed 32-bit range. Use linear
// time and constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn single_number(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0137.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn interleaved_repetitions() {
    assert_eq!(Solution::single_number(vec![2, 2, 2, 1]), 1);
    assert_eq!(Solution::single_number(vec![4, 1, 2, 1, 2, 1, 2]), 4);
    assert_eq!(
        Solution::single_number(vec![3, -1, 0, 3, -1, 0, 3, -1, 0, 2]),
        2
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn zero_and_signs() {
    assert_eq!(Solution::single_number(vec![-7, 0, -7, 0, -7, 0, -5]), -5);
    assert_eq!(Solution::single_number(vec![-1, -1, -1, 0]), 0);
    assert_eq!(Solution::single_number(vec![0, 0, 0, -1]), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn single_and_extreme_values() {
    assert_eq!(Solution::single_number(vec![1]), 1);
    assert_eq!(
        Solution::single_number(vec![i32::MAX, i32::MAX, i32::MAX, i32::MIN]),
        i32::MIN
    );
    assert_eq!(
        Solution::single_number(vec![i32::MIN, i32::MIN, i32::MIN, i32::MAX]),
        i32::MAX
    );
}
