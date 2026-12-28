// 81. Search in Rotated Sorted Array II (Medium)
// https://leetcode.com/problems/search-in-rotated-sorted-array-ii/
//
// A nonempty array was sorted in nondecreasing order and then cyclically shifted by an
// unknown amount, possibly zero. Values may repeat. Return whether the target occurs in the
// resulting array. Try to minimize the number of inspected elements even when equal values
// straddle the rotation point.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0081.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn rotated_with_repetitions() {
    assert!(Solution::search(vec![2, 5, 6, 0, 0, 1, 2], 0));
    assert!(!Solution::search(vec![2, 5, 6, 0, 0, 1, 2], 3));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn equal_endpoints_hide_the_pivot() {
    assert!(Solution::search(vec![1, 0, 1, 1, 1], 0));
    assert!(Solution::search(vec![1, 1, 1, 0, 1], 0));
    assert!(Solution::search(vec![4; 9], 4));
    assert!(!Solution::search(vec![4; 9], 3));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn single_and_unrotated() {
    assert!(Solution::search(vec![-3], -3));
    assert!(!Solution::search(vec![-3], 0));
    assert!(Solution::search(vec![-4, -4, -1, 2], 2));
}
