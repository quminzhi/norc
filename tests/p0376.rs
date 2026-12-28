// 376. Wiggle Subsequence (Medium)
// https://leetcode.com/problems/wiggle-subsequence/
//
// Return the length of a longest subsequence whose consecutive differences alternate strictly
// between positive and negative. Start with either sign. Equal adjacent values cannot form a
// step. A single element is a valid subsequence. There are 1 to 1000 elements.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn wiggle_max_length(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0376.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn changes_of_direction() {
    assert_eq!(Solution::wiggle_max_length(vec![1, 7, 4, 9, 2, 5]), 6);
    assert_eq!(
        Solution::wiggle_max_length(vec![1, 17, 5, 10, 13, 15, 10, 5, 16, 8]),
        7
    );
    assert_eq!(Solution::wiggle_max_length(vec![3, 1, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn flat_and_monotone() {
    assert_eq!(Solution::wiggle_max_length(vec![4]), 1);
    assert_eq!(Solution::wiggle_max_length(vec![2, 2, 2]), 1);
    assert_eq!(Solution::wiggle_max_length(vec![1, 2, 3, 4]), 2);
    assert_eq!(Solution::wiggle_max_length(vec![5, 4, 4, 1]), 2);
    assert_eq!(Solution::wiggle_max_length(vec![4, 4, 6, 6, 5, 5, 8]), 4);
}
