// 33. Search in Rotated Sorted Array (Medium)
// https://leetcode.com/problems/search-in-rotated-sorted-array/
//
// The array was strictly increasing before a possible cyclic rotation. Return the zero-based
// index of target in the array as given, or -1 if absent. There are 1 to 5,000 distinct
// integers. Your search must run in O(log n) time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0033.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn both_sides_of_rotation() {
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 7), 3);
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
    assert_eq!(Solution::search(vec![3, 1], 1), 1);
    assert_eq!(Solution::search(vec![2, 3, 4, 5, 1], 2), 0);
    assert_eq!(Solution::search(vec![5, -2, 0, 3], 0), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn unrotated_or_single() {
    assert_eq!(Solution::search(vec![1], 0), -1);
    assert_eq!(Solution::search(vec![1], 1), 0);
    assert_eq!(Solution::search(vec![-8, -1, 0, 5], 5), 3);
    assert_eq!(Solution::search(vec![1, 3, 5], 2), -1);
}
