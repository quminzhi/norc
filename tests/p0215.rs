// 215. Kth Largest Element in an Array (Medium)
// https://leetcode.com/problems/kth-largest-element-in-an-array/
//
// Return the kth largest entry in a nonempty integer array. Count equal entries separately.
// The one-based rank k does not exceed the array length, which is at most 100,000. Try to
// avoid fully sorting the array.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0215.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn include_duplicates() {
    assert_eq!(Solution::find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
    assert_eq!(
        Solution::find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4),
        4
    );
    assert_eq!(Solution::find_kth_largest(vec![1, 1, 1], 2), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn extreme_ranks() {
    assert_eq!(Solution::find_kth_largest(vec![-5, -1, -3], 3), -5);
    assert_eq!(Solution::find_kth_largest(vec![3, -4, 9, 0], 1), 9);
    assert_eq!(Solution::find_kth_largest(vec![7], 1), 7);
}
