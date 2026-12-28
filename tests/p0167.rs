// 167. Two Sum II - Input Array Is Sorted (Medium)
// https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/
//
// The input numbers are in nondecreasing order. Return the two distinct positions whose
// values sum to target. Positions start at 1 and must appear in increasing order. Exactly one
// pair exists. Use constant extra space. There are 2 to 30,000 values. Each value and the
// target lie in [-1000, 1000].

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0167.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn one_based_indices() {
    assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![1, 2]);
    assert_eq!(Solution::two_sum(vec![2, 3, 4], 6), vec![1, 3]);
    assert_eq!(Solution::two_sum(vec![1, 2, 4, 9, 13], 22), vec![4, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn different_positions_may_have_equal_values() {
    assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![1, 2]);
    assert_eq!(Solution::two_sum(vec![-3, 0, 0, 5], 0), vec![2, 3]);
    assert_eq!(Solution::two_sum(vec![1, 2, 3, 4, 4], 8), vec![4, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn signed_values() {
    assert_eq!(Solution::two_sum(vec![-1, 0], -1), vec![1, 2]);
    assert_eq!(Solution::two_sum(vec![-1000, -4, 1, 1000], 0), vec![1, 4]);
    assert_eq!(Solution::two_sum(vec![-9, -7, -4, -1], -8), vec![2, 4]);
}
