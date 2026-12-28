// 370. Range Addition (Medium)
// https://leetcode.com/problems/range-addition/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Start with length zeroes. For each update [start, end, delta], add delta to every index in
// the inclusive zero-based range start..=end. All ranges are valid and delta may be negative.
// Return the final array.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn get_modified_array(length: i32, updates: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0370.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0370")]
fn overlapping_updates() {
    assert_eq!(
        Solution::get_modified_array(5, vec![vec![1, 3, 2], vec![2, 4, 3], vec![0, 2, -2]]),
        vec![-2, 0, 3, 5, 3]
    );
    assert_eq!(
        Solution::get_modified_array(3, vec![vec![0, 2, 2], vec![0, 2, -2]]),
        vec![0, 0, 0]
    );
    assert_eq!(
        Solution::get_modified_array(4, vec![vec![0, 3, -4], vec![1, 2, 7]]),
        vec![-4, 3, 3, -4]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0370")]
fn endpoints_and_singletons() {
    assert_eq!(
        Solution::get_modified_array(1, vec![vec![0, 0, 4]]),
        vec![4]
    );
    assert_eq!(Solution::get_modified_array(4, vec![]), vec![0, 0, 0, 0]);
    assert_eq!(
        Solution::get_modified_array(5, vec![vec![0, 0, 7], vec![4, 4, 9]]),
        vec![7, 0, 0, 0, 9]
    );
}
