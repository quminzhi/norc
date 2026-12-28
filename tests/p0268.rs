// 268. Missing Number (Easy)
// https://leetcode.com/problems/missing-number/
//
// An unsorted array of length n contains distinct integers from 0 through n, so precisely one
// candidate is absent. Return that value. Aim for linear time and constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn missing_number(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0268.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn missing_inside() {
    assert_eq!(Solution::missing_number(vec![3, 0, 1]), 2);
    assert_eq!(Solution::missing_number(vec![9, 6, 4, 2, 3, 5, 7, 0, 1]), 8);
    assert_eq!(Solution::missing_number(vec![2, 0]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn endpoints() {
    assert_eq!(Solution::missing_number(vec![0]), 1);
    assert_eq!(Solution::missing_number(vec![1]), 0);
    assert_eq!(Solution::missing_number(vec![0, 1]), 2);
    assert_eq!(Solution::missing_number(vec![2, 1, 3]), 0);
}
