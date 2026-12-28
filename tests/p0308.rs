// 308. Range Sum Query 2D - Mutable (Medium)
// https://leetcode.com/problems/range-sum-query-2d-mutable/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Start with a nonempty rectangular matrix. update(row,col,val) replaces the value of one
// cell. sum_region(row1,col1,row2,col2) returns the current sum of the inclusive rectangle
// bounded by the two corners. All coordinates are valid and zero-based. The answers fit a
// signed 32-bit integer.

#[cfg(not(feature = "reference"))]
struct NumMatrix {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl NumMatrix {
    fn new(matrix: Vec<Vec<i32>>) -> Self {
        todo!()
    }
    fn update(&mut self, row: i32, col: i32, val: i32) {
        todo!()
    }
    fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0308.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0308")]
fn interleaved_queries_and_updates() {
    let mut m = NumMatrix::new(vec![
        vec![3, 0, 1, 4, 2],
        vec![5, 6, 3, 2, 1],
        vec![1, 2, 0, 1, 5],
        vec![4, 1, 0, 1, 7],
        vec![1, 0, 3, 0, 5],
    ]);
    assert_eq!(m.sum_region(2, 1, 4, 3), 8);
    m.update(3, 2, 2);
    assert_eq!(m.sum_region(2, 1, 4, 3), 10);
    m.update(3, 2, 2);
    assert_eq!(m.sum_region(3, 2, 3, 2), 2);
    assert_eq!(m.sum_region(1, 1, 2, 2), 11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0308")]
fn corners_and_singletons() {
    let mut m = NumMatrix::new(vec![vec![-1, 2], vec![1, 4]]);
    m.update(0, 0, -9);
    m.update(1, 1, -1);
    assert_eq!(m.sum_region(0, 0, 1, 1), -7);
    assert_eq!(m.sum_region(0, 1, 1, 1), 1);
    assert_eq!(m.sum_region(0, 0, 0, 1), -7);
    let mut a = NumMatrix::new(vec![vec![1]]);
    a.update(0, 0, 8);
    assert_eq!(a.sum_region(0, 0, 0, 0), 8);
}
