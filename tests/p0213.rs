// 213. House Robber II (Medium)
// https://leetcode.com/problems/house-robber-ii/
//
// A circle of 1 to 100 houses has nonnegative amounts of cash. Choose houses with no adjacent
// pair, including the first and last when there is more than one house. Return the largest
// total cash amount.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0213.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0213")]
fn circle_wraparound() {
    assert_eq!(Solution::rob(vec![2, 3, 2]), 3);
    assert_eq!(Solution::rob(vec![1, 2, 3, 1]), 4);
    assert_eq!(Solution::rob(vec![10, 1, 1, 10]), 11);
    assert_eq!(Solution::rob(vec![5, 1, 2, 6, 7]), 11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0213")]
fn small_circles() {
    assert_eq!(Solution::rob(vec![0]), 0);
    assert_eq!(Solution::rob(vec![9]), 9);
    assert_eq!(Solution::rob(vec![7, 2]), 7);
    assert_eq!(Solution::rob(vec![1, 2, 3]), 3);
}
