// 73. Set Matrix Zeroes (Medium)
// https://leetcode.com/problems/set-matrix-zeroes/
//
// For every zero in the original nonempty rectangular matrix, replace its entire row and
// column with zeroes. Change the matrix in place. Newly written zeroes must not trigger more
// replacements. Values can span the signed 32-bit range. Aim for constant extra space.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0073.rs");

struct Solution;

fn check(mut matrix: Vec<Vec<i32>>, expected: Vec<Vec<i32>>) {
    Solution::set_zeroes(&mut matrix);
    assert_eq!(matrix, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0073")]
fn original_zeroes_only() {
    check(
        vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]],
        vec![vec![1, 0, 1], vec![0, 0, 0], vec![1, 0, 1]],
    );
    check(
        vec![vec![0, 1, 2, 0], vec![3, 4, 5, 2], vec![1, 3, 1, 5]],
        vec![vec![0, 0, 0, 0], vec![0, 4, 5, 0], vec![0, 3, 1, 0]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0073")]
fn first_row_and_column() {
    check(
        vec![vec![1, 0, 3], vec![0, 5, 6], vec![7, 8, 9]],
        vec![vec![0, 0, 0], vec![0, 0, 0], vec![0, 0, 9]],
    );
    check(vec![vec![1, 0, 3]], vec![vec![0, 0, 0]]);
    check(
        vec![vec![1], vec![0], vec![3]],
        vec![vec![0], vec![0], vec![0]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0073")]
fn all_or_no_zeroes() {
    check(vec![vec![0, 0], vec![0, 0]], vec![vec![0, 0], vec![0, 0]]);
    check(
        vec![vec![i32::MIN, 1], vec![2, i32::MAX]],
        vec![vec![i32::MIN, 1], vec![2, i32::MAX]],
    );
}
