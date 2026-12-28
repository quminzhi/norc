// 62. Unique Paths (Medium)
// https://leetcode.com/problems/unique-paths/
//
// A robot starts at the top-left cell of a grid with m rows and n columns. Each step moves
// exactly one cell right or down. Count the distinct paths to the bottom-right cell. Both
// dimensions are between 1 and 100 and the answer is at most 2,000,000,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn unique_paths(m: i32, n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0062.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn examples() {
    assert_eq!(Solution::unique_paths(3, 7), 28);
    assert_eq!(Solution::unique_paths(3, 2), 3);
    assert_eq!(Solution::unique_paths(2, 3), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn one_possible_path() {
    assert_eq!(Solution::unique_paths(1, 1), 1);
    assert_eq!(Solution::unique_paths(100, 1), 1);
    assert_eq!(Solution::unique_paths(1, 100), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn larger_grids() {
    assert_eq!(Solution::unique_paths(7, 7), 924);
    assert_eq!(Solution::unique_paths(17, 18), 1166803110);
}
