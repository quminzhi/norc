// 325. Maximum Size Subarray Sum Equals k (Medium)
// https://leetcode.com/problems/maximum-size-subarray-sum-equals-k/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Return the greatest length of a contiguous subarray with sum exactly k. Return 0 when none
// exists. The array can contain zeros and negative numbers. Aim for linear time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_sub_array_len(nums: Vec<i32>, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0325.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn signed_sums() {
    assert_eq!(Solution::max_sub_array_len(vec![1, -1, 5, -2, 3], 3), 4);
    assert_eq!(Solution::max_sub_array_len(vec![-2, -1, 2, 1], 1), 2);
    assert_eq!(Solution::max_sub_array_len(vec![-1, -2, -3], -5), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn earliest_prefix_and_absence() {
    assert_eq!(Solution::max_sub_array_len(vec![1, -1, 1, -1], 0), 4);
    assert_eq!(Solution::max_sub_array_len(vec![0, 0, 0], 0), 3);
    assert_eq!(Solution::max_sub_array_len(vec![8], 4), 0);
    assert_eq!(Solution::max_sub_array_len(vec![7], 7), 1);
}
