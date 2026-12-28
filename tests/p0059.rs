// 59. Spiral Matrix II (Medium)
// https://leetcode.com/problems/spiral-matrix-ii/
//
// Build an n by n matrix for 1 <= n <= 20. Write the integers 1 through n squared in a
// clockwise spiral, starting at the upper-left corner and moving right. Move to the inner
// square after finishing each boundary.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate_matrix(n: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0059.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn small_squares() {
    assert_eq!(Solution::generate_matrix(1), vec![vec![1]]);
    assert_eq!(Solution::generate_matrix(2), vec![vec![1, 2], vec![4, 3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn odd_sized_center() {
    assert_eq!(
        Solution::generate_matrix(3),
        vec![vec![1, 2, 3], vec![8, 9, 4], vec![7, 6, 5]]
    );
    assert_eq!(
        Solution::generate_matrix(5),
        vec![
            vec![1, 2, 3, 4, 5],
            vec![16, 17, 18, 19, 6],
            vec![15, 24, 25, 20, 7],
            vec![14, 23, 22, 21, 8],
            vec![13, 12, 11, 10, 9]
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn even_inner_ring() {
    assert_eq!(
        Solution::generate_matrix(4),
        vec![
            vec![1, 2, 3, 4],
            vec![12, 13, 14, 5],
            vec![11, 16, 15, 6],
            vec![10, 9, 8, 7]
        ]
    );
}
