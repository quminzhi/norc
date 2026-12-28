// 377. Combination Sum IV (Medium)
// https://leetcode.com/problems/combination-sum-iv/
//
// Given distinct positive numbers, count ordered sequences of these numbers with sum target.
// Reuse is allowed. The target is between 1 and 1000 and the final answer fits in i32.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum4(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0377.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0377")]
fn order_and_reuse() {
    assert_eq!(Solution::combination_sum4(vec![1, 2, 3], 4), 7);
    assert_eq!(Solution::combination_sum4(vec![3, 1], 4), 3);
    assert_eq!(Solution::combination_sum4(vec![2, 4], 8), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0377")]
fn missing_and_large_targets() {
    assert_eq!(Solution::combination_sum4(vec![9], 3), 0);
    assert_eq!(Solution::combination_sum4(vec![2], 6), 1);
    assert_eq!(Solution::combination_sum4(vec![4, 6], 7), 0);
    assert_eq!(Solution::combination_sum4(vec![1, 2], 45), 1836311903);
    assert_eq!(Solution::combination_sum4(vec![2, 4], 999), 0);
}
