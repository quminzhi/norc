// 259. 3Sum Smaller (Medium)
// https://leetcode.com/problems/3sum-smaller/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Count index triples i < j < k for which nums[i] + nums[j] + nums[k] is strictly less than
// target. Different positions count separately even for equal values. The length is at most
// 3,500, and values and target range from -100 to 100. Use i64 because the count can exceed
// i32.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn three_sum_smaller(nums: Vec<i32>, target: i32) -> i64 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0259.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn strict_inequality() {
    assert_eq!(Solution::three_sum_smaller(vec![-2, 0, 1, 3], 2), 2);
    assert_eq!(Solution::three_sum_smaller(vec![1, 2, 3], 6), 0);
    assert_eq!(Solution::three_sum_smaller(vec![1, 2, 3], 7), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn duplicates_and_short_arrays() {
    assert_eq!(Solution::three_sum_smaller(vec![0, 0, 0, 0], 1), 4);
    assert_eq!(Solution::three_sum_smaller(vec![0, 0, 0, 0], 0), 0);
    assert_eq!(Solution::three_sum_smaller(vec![], 0), 0);
    assert_eq!(Solution::three_sum_smaller(vec![2, 4], 9), 0);
    assert_eq!(Solution::three_sum_smaller(vec![-3, -3, -1, 2], -3), 2);
    assert_eq!(Solution::three_sum_smaller(vec![0; 3500], 1), 7_139_709_500);
}
