// 64. Minimum Path Sum (Medium)
// https://leetcode.com/problems/minimum-path-sum/
//
// Travel from the top-left corner to the bottom-right corner of a nonempty rectangular grid
// of nonnegative integers. Only rightward and downward steps are allowed. Minimize the sum of
// the visited cells, counting both endpoints, and return that sum.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0064.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn examples() {
    assert_eq!(
        Solution::min_path_sum(vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]]),
        7
    );
    assert_eq!(
        Solution::min_path_sum(vec![vec![1, 2, 3], vec![4, 5, 6]]),
        12
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn only_one_route() {
    assert_eq!(Solution::min_path_sum(vec![vec![9]]), 9);
    assert_eq!(Solution::min_path_sum(vec![vec![0, 1, 2]]), 3);
    assert_eq!(Solution::min_path_sum(vec![vec![4], vec![3], vec![0]]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn zeroes_and_detours() {
    assert_eq!(Solution::min_path_sum(vec![vec![0, 0], vec![0, 0]]), 0);
    assert_eq!(
        Solution::min_path_sum(vec![vec![1, 1, 90], vec![3, 90, 90], vec![1, 1, 1]]),
        7
    );
}
