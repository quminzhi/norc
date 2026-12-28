// 217. Contains Duplicate (Easy)
// https://leetcode.com/problems/contains-duplicate/
//
// Given 1 to 100,000 integers, decide whether any value occurs at more than one position.
// Inputs may be negative.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn contains_duplicate(nums: Vec<i32>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0217.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn duplicates() {
    assert!(Solution::contains_duplicate(vec![1, 2, 3, 1]));
    assert!(Solution::contains_duplicate(vec![3, 3]));
    assert!(Solution::contains_duplicate(vec![-1, 0, 1, -1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn distinct() {
    assert!(!Solution::contains_duplicate(vec![1, 2, 3, 4]));
    assert!(!Solution::contains_duplicate(vec![0]));
    assert!(!Solution::contains_duplicate(vec![-1000000000, 1000000000]));
}
