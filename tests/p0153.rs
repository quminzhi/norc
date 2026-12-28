// 153. Find Minimum in Rotated Sorted Array (Medium)
// https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/
//
// A strictly increasing integer array was rotated cyclically by an unknown number of
// positions, possibly its entire length. Find its smallest value in O(log n) time. The array
// has 1 to 5,000 distinct numbers from -5,000 through 5,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0153.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn minimum_in_the_middle() {
    assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
    assert_eq!(Solution::find_min(vec![4, 5, 6, 7, 0, 1, 2]), 0);
    assert_eq!(Solution::find_min(vec![-1, 0, 1, -5, -3]), -5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn pivot_at_an_end() {
    assert_eq!(Solution::find_min(vec![11, 13, 15, 17]), 11);
    assert_eq!(Solution::find_min(vec![2, 3, 4, 1]), 1);
    assert_eq!(Solution::find_min(vec![5000, -5000, -1, 0]), -5000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0153")]
fn one_or_two_items() {
    assert_eq!(Solution::find_min(vec![2]), 2);
    assert_eq!(Solution::find_min(vec![2, 1]), 1);
    assert_eq!(Solution::find_min(vec![1, 2]), 1);
}
