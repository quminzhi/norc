// 54. Spiral Matrix (Medium)
// https://leetcode.com/problems/spiral-matrix/
//
// Visit every entry of a nonempty rectangular matrix in clockwise spiral order. Start at the
// upper-left corner, move right across the top row, then follow the outer edge before
// entering the next inner layer. Return the visited values in sequence.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0054.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn square_and_wide() {
    assert_eq!(
        Solution::spiral_order(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
        vec![1, 2, 3, 6, 9, 8, 7, 4, 5]
    );
    assert_eq!(
        Solution::spiral_order(vec![
            vec![1, 2, 3, 4],
            vec![5, 6, 7, 8],
            vec![9, 10, 11, 12]
        ]),
        vec![1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn single_row_or_column() {
    assert_eq!(Solution::spiral_order(vec![vec![-3]]), vec![-3]);
    assert_eq!(Solution::spiral_order(vec![vec![2, 1, 0]]), vec![2, 1, 0]);
    assert_eq!(
        Solution::spiral_order(vec![vec![2], vec![1], vec![0]]),
        vec![2, 1, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn narrow_or_tall() {
    assert_eq!(
        Solution::spiral_order(vec![vec![1, 2], vec![3, 4], vec![5, 6]]),
        vec![1, 2, 4, 6, 5, 3]
    );
    assert_eq!(
        Solution::spiral_order(vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![7, 8, 9],
            vec![10, 11, 12]
        ]),
        vec![1, 2, 3, 6, 9, 12, 11, 10, 7, 4, 5, 8]
    );
}
