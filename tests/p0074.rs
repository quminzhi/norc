// 74. Search a 2D Matrix (Medium)
// https://leetcode.com/problems/search-a-2d-matrix/
//
// Decide whether a target occurs in an m by n integer matrix. Each row is nondecreasing.
// After the first row, the first number of each row exceeds the last number of the row above.
// The matrix is nonempty. Use O(log(m * n)) time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0074.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn examples() {
    assert!(Solution::search_matrix(
        vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
        3
    ));
    assert!(!Solution::search_matrix(
        vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
        13
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn boundaries_and_gaps() {
    assert!(Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], -3));
    assert!(Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 4));
    assert!(!Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 0));
    assert!(!Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 5));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn thin_matrices() {
    assert!(!Solution::search_matrix(vec![vec![1]], 0));
    assert!(Solution::search_matrix(vec![vec![1]], 1));
    assert!(Solution::search_matrix(vec![vec![-1, -1, 2]], -1));
    assert!(Solution::search_matrix(vec![vec![-4], vec![2], vec![7]], 2));
}
