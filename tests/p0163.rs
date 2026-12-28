// 163. Missing Ranges (Easy)
// https://leetcode.com/problems/missing-ranges/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// An inclusive integer interval [lower, upper] contains a sorted array of distinct numbers.
// Return the shortest list of disjoint inclusive intervals covering exactly the numbers that
// are absent from the array. Sort the intervals by starting point and represent an isolated
// missing value x as [x, x]. There are at most 100 input numbers. The bounds satisfy -10^9 <=
// lower <= upper <= 10^9.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_missing_ranges(nums: Vec<i32>, lower: i32, upper: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0163.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn interior_and_trailing_gaps() {
    assert_eq!(
        Solution::find_missing_ranges(vec![0, 1, 3, 50, 75], 0, 99),
        vec![vec![2, 2], vec![4, 49], vec![51, 74], vec![76, 99]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![-2, 0, 1], -4, 2),
        vec![vec![-4, -3], vec![-1, -1], vec![2, 2]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn complete_coverage() {
    assert!(Solution::find_missing_ranges(vec![2], 2, 2).is_empty());
    assert!(Solution::find_missing_ranges(vec![1, 2, 3], 1, 3).is_empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0163")]
fn empty_or_widely_spaced() {
    assert_eq!(
        Solution::find_missing_ranges(vec![], 7, 7),
        vec![vec![7, 7]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![], -2, 2),
        vec![vec![-2, 2]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![-1000000000, 1000000000], -1000000000, 1000000000),
        vec![vec![-999999999, 999999999]]
    );
    assert_eq!(
        Solution::find_missing_ranges(vec![3], 1, 3),
        vec![vec![1, 2]]
    );
}
