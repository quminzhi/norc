// 34. Find First and Last Position of Element in Sorted Array (Medium)
// https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/
//
// Find both endpoints of the run of target in a nondecreasing array of up to 100,000
// integers. Return the inclusive zero-based indices [first, last]. Return [-1, -1] when
// target is absent. Use O(log n) time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0034.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn runs_at_each_position() {
    assert_eq!(
        Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8),
        vec![3, 4]
    );
    assert_eq!(Solution::search_range(vec![1, 1, 2], 1), vec![0, 1]);
    assert_eq!(Solution::search_range(vec![1, 2, 2], 2), vec![1, 2]);
    assert_eq!(Solution::search_range(vec![9, 9, 9, 9], 9), vec![0, 3]);
    assert_eq!(Solution::search_range(vec![0], 0), vec![0, 0]);
    assert_eq!(Solution::search_range(vec![-4, 0, 7], 0), vec![1, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn missing_or_empty() {
    assert_eq!(Solution::search_range(vec![], 0), vec![-1, -1]);
    assert_eq!(
        Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6),
        vec![-1, -1]
    );
    assert_eq!(Solution::search_range(vec![1], 2), vec![-1, -1]);
    assert_eq!(Solution::search_range(vec![2, 3], 0), vec![-1, -1]);
}
