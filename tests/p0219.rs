// 219. Contains Duplicate II (Easy)
// https://leetcode.com/problems/contains-duplicate-ii/
//
// Given an integer array and a nonnegative k, decide whether two distinct positions hold the
// same value and differ by at most k. The array can contain up to 100,000 entries.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0219.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn exact_distance() {
    assert!(Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 3));
    assert!(!Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 2));
    assert!(!Solution::contains_nearby_duplicate(
        vec![1, 2, 3, 1, 2, 3],
        2
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn nearby_and_overlapping() {
    assert!(Solution::contains_nearby_duplicate(vec![1, 0, 1, 1], 1));
    assert!(!Solution::contains_nearby_duplicate(vec![3, 3], 0));
    assert!(Solution::contains_nearby_duplicate(vec![-3, 2, -3], 9));
    assert!(!Solution::contains_nearby_duplicate(vec![1], 2));
}
