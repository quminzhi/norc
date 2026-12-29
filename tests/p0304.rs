// 304. Range Sum Query 2D - Immutable (Medium)
// https://leetcode.com/problems/range-sum-query-2d-immutable/
//
// Build a read-only NumMatrix from a nonempty rectangular grid. Return the sum of each
// requested rectangle from (row1,col1) through (row2,col2), including both corners. Indices
// are valid and zero-based. Answer each query in constant time.

struct NumMatrix {}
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
include!("cases/p0304.rs");
