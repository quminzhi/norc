// 260. Single Number III (Medium)
// https://leetcode.com/problems/single-number-iii/
//
// Exactly two distinct values occur once in the array, and every other value occurs twice.
// Return both unique values in either order. The integers are signed 32-bit values. Use
// linear time and constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn single_number(nums: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0260.rs");

struct Solution;

fn check(nums: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::single_number(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0260")]
fn mixed_values() {
    check(vec![1, 2, 1, 3, 2, 5], vec![3, 5]);
    check(vec![-1, 0], vec![-1, 0]);
    check(vec![0, 1, 0, 2], vec![1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0260")]
fn high_bit_and_negative_values() {
    check(vec![i32::MIN, 0, 5, 5], vec![i32::MIN, 0]);
    check(vec![i32::MAX, i32::MIN, -1, -1], vec![i32::MAX, i32::MIN]);
    check(vec![-3, -3, -2, -1], vec![-2, -1]);
}
