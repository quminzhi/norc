// 53. Maximum Subarray (Medium)
// https://leetcode.com/problems/maximum-subarray/
//
// Return the greatest sum of any contiguous nonempty slice of a nonempty integer array.
// Values may be positive, negative, or zero. The result fits in a signed 32-bit integer. As a
// follow-up, aim for time linear in the array length.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0053.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn best_range_can_be_internal() {
    assert_eq!(
        Solution::max_sub_array(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4]),
        6
    );
    assert_eq!(Solution::max_sub_array(vec![1, -3, 5, -2, 6, -9]), 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn must_take_at_least_one() {
    assert_eq!(Solution::max_sub_array(vec![-5]), -5);
    assert_eq!(Solution::max_sub_array(vec![-9, -1, -5]), -1);
    assert_eq!(Solution::max_sub_array(vec![-1, 0, -2]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn endpoint_ranges() {
    assert_eq!(Solution::max_sub_array(vec![5, 4, -1, 7, 8]), 23);
    assert_eq!(Solution::max_sub_array(vec![4, -5, 2]), 4);
    assert_eq!(Solution::max_sub_array(vec![-9, 1, 2, 3]), 6);
    assert_eq!(Solution::max_sub_array(vec![0, 0]), 0);
}
