// 209. Minimum Size Subarray Sum (Medium)
// https://leetcode.com/problems/minimum-size-subarray-sum/
//
// For an array of up to 100,000 positive integers, find the length of the shortest contiguous
// subarray whose sum reaches or exceeds the positive target. Return 0 when no subarray
// qualifies.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0209.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn window_boundaries() {
    assert_eq!(Solution::min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
    assert_eq!(Solution::min_sub_array_len(4, vec![1, 4, 4]), 1);
    assert_eq!(Solution::min_sub_array_len(8, vec![2, 2, 2, 2]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn absent_or_overshoot() {
    assert_eq!(Solution::min_sub_array_len(11, vec![1, 1, 1, 1, 1]), 0);
    assert_eq!(Solution::min_sub_array_len(3, vec![5]), 1);
    assert_eq!(Solution::min_sub_array_len(8, vec![2, 5, 4, 1, 2]), 2);
    assert_eq!(Solution::min_sub_array_len(100, vec![99]), 0);
}
