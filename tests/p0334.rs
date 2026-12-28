// 334. Increasing Triplet Subsequence (Medium)
// https://leetcode.com/problems/increasing-triplet-subsequence/
//
// Return whether three indices i < j < k exist with nums[i] < nums[j] < nums[k]. The values
// may repeat and need not be adjacent. Aim for linear time and constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn increasing_triplet(nums: Vec<i32>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0334.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0334")]
fn nonadjacent_and_extreme() {
    assert!(Solution::increasing_triplet(vec![1, 2, 3]));
    assert!(Solution::increasing_triplet(vec![2, 1, 5, 0, 4, 6]));
    assert!(Solution::increasing_triplet(vec![1, 3, 0, 4]));
    assert!(Solution::increasing_triplet(vec![i32::MIN, 0, i32::MAX]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0334")]
fn strict_inequalities() {
    assert!(!Solution::increasing_triplet(vec![1, 2]));
    assert!(!Solution::increasing_triplet(vec![5, 4, 3, 2, 1]));
    assert!(!Solution::increasing_triplet(vec![1, 1, 2, 2]));
    assert!(!Solution::increasing_triplet(vec![1, 1, 1]));
}
