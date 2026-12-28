// 304. Range Sum Query 2D - Immutable (Medium)
// https://leetcode.com/problems/range-sum-query-2d-immutable/
//
// Build a read-only NumMatrix from a nonempty rectangular grid. Return the sum of each
// requested rectangle from (row1,col1) through (row2,col2), including both corners. Indices
// are valid and zero-based. Answer each query in constant time.

#[cfg(not(feature = "reference"))]
struct NumMatrix {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl NumMatrix {
    fn new(matrix: Vec<Vec<i32>>) -> Self {
        todo!()
    }

    fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0304.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0304")]
fn overlapping_regions() {
    let m = NumMatrix::new(vec![
        vec![3, 0, 1, 4, 2],
        vec![5, 6, 3, 2, 1],
        vec![1, 2, 0, 1, 5],
        vec![4, 1, 0, 1, 7],
        vec![1, 0, 3, 0, 5],
    ]);
    assert_eq!(m.sum_region(2, 1, 4, 3), 8);
    assert_eq!(m.sum_region(1, 1, 2, 2), 11);
    assert_eq!(m.sum_region(1, 2, 2, 4), 12);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0304")]
fn rows_columns_and_cells() {
    let m = NumMatrix::new(vec![vec![-3, 1], vec![4, -5]]);
    assert_eq!(m.sum_region(0, 0, 1, 1), -3);
    assert_eq!(m.sum_region(0, 0, 0, 1), -2);
    assert_eq!(m.sum_region(0, 1, 1, 1), -4);
    assert_eq!(m.sum_region(1, 1, 1, 1), -5);
    assert_eq!(NumMatrix::new(vec![vec![42]]).sum_region(0, 0, 0, 0), 42);
}
