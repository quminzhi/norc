// 311. Sparse Matrix Multiplication (Medium)
// https://leetcode.com/problems/sparse-matrix-multiplication/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Multiply an m by k integer matrix by a k by n integer matrix. Both are nonempty,
// rectangular and mostly zero. Return the m by n product. Each entry is the dot product of a
// row of mat1 and a column of mat2. Each dimension is at most 200, and all input values are
// between -100 and 100.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn multiply(mat1: Vec<Vec<i32>>, mat2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0311.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0311")]
fn rectangular_products() {
    assert_eq!(
        Solution::multiply(
            vec![vec![1, 0, 0], vec![-1, 0, 3]],
            vec![vec![7, 0, 0], vec![0, 0, 0], vec![0, 0, 1]]
        ),
        vec![vec![7, 0, 0], vec![-7, 0, 3]]
    );
    assert_eq!(
        Solution::multiply(
            vec![vec![1, 2, 0], vec![0, 3, 4]],
            vec![vec![2, 0], vec![0, 3], vec![-1, 1]]
        ),
        vec![vec![2, 6], vec![-4, 13]]
    );
    assert_eq!(
        Solution::multiply(vec![vec![1, 0, -1]], vec![vec![2], vec![9], vec![2]]),
        vec![vec![0]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0311")]
fn zeros_and_signs() {
    assert_eq!(
        Solution::multiply(vec![vec![0]], vec![vec![1]]),
        vec![vec![0]]
    );
    assert_eq!(
        Solution::multiply(vec![vec![-2]], vec![vec![4, 0, -3]]),
        vec![vec![-8, 0, 6]]
    );
    assert_eq!(
        Solution::multiply(vec![vec![0], vec![0]], vec![vec![0, 1]]),
        vec![vec![0, 0], vec![0, 0]]
    );
}
