// 120. Triangle (Medium)
// https://leetcode.com/problems/triangle/
//
// A triangular grid has 1 to 200 rows, starting with one value and growing by one value per
// row. Starting at the top, move down one row at a time. From column j you may move only to
// column j or j + 1 in the next row. Return the smallest possible sum of all visited entries
// including both endpoints. Entries can be negative.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn minimum_total(triangle: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0120.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn mixed_paths() {
    assert_eq!(
        Solution::minimum_total(vec![vec![2], vec![3, 4], vec![6, 5, 7], vec![4, 1, 8, 3]]),
        11
    );
    assert_eq!(
        Solution::minimum_total(vec![vec![1], vec![2, 3], vec![9, 9, 0]]),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn negative_entries() {
    assert_eq!(Solution::minimum_total(vec![vec![-10]]), -10);
    assert_eq!(
        Solution::minimum_total(vec![vec![-1], vec![2, 3], vec![1, -1, -3]]),
        -1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn edge_paths_and_ties() {
    assert_eq!(
        Solution::minimum_total(vec![vec![1], vec![2, 9], vec![3, 8, 9]]),
        6
    );
    assert_eq!(
        Solution::minimum_total(vec![vec![0], vec![0, 0], vec![0, 0, 0]]),
        0
    );
}
