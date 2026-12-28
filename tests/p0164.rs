// 164. Maximum Gap (Medium)
// https://leetcode.com/problems/maximum-gap/
//
// Return the largest difference between neighboring values in the array's nondecreasing
// ordering. If the array has fewer than two elements, return zero. Use linear time and linear
// extra space. The input has 1 to 100,000 elements between 0 and 10^9.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn maximum_gap(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0164.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn unsorted_and_uneven_gaps() {
    assert_eq!(Solution::maximum_gap(vec![3, 6, 9, 1]), 3);
    assert_eq!(Solution::maximum_gap(vec![10, 1, 4, 8]), 4);
    assert_eq!(Solution::maximum_gap(vec![1, 4, 2, 20, 19]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn ties_and_short_inputs() {
    assert_eq!(Solution::maximum_gap(vec![10]), 0);
    assert_eq!(Solution::maximum_gap(vec![2, 2, 2]), 0);
    assert_eq!(Solution::maximum_gap(vec![7, 3]), 4);
    assert_eq!(Solution::maximum_gap(vec![9, 1, 9, 3, 3]), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0164")]
fn wide_ranges() {
    assert_eq!(Solution::maximum_gap(vec![0, 1000000000]), 1000000000);
    assert_eq!(Solution::maximum_gap(vec![999999999, 2, 1, 3]), 999999996);
}
