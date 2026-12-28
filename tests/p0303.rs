// 303. Range Sum Query - Immutable (Easy)
// https://leetcode.com/problems/range-sum-query-immutable/
//
// Build a read-only NumArray from a nonempty integer array. Each sum_range(left,right) query
// asks for the sum between two valid zero-based indices, both included. Support repeated
// queries without changing the array.

#[cfg(not(feature = "reference"))]
struct NumArray {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl NumArray {
    fn new(nums: Vec<i32>) -> Self {
        todo!()
    }

    fn sum_range(&self, left: i32, right: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0303.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn overlapping_queries() {
    let a = NumArray::new(vec![-2, 0, 3, -5, 2, -1]);
    assert_eq!(a.sum_range(0, 2), 1);
    assert_eq!(a.sum_range(2, 5), -1);
    assert_eq!(a.sum_range(0, 5), -3);
    assert_eq!(a.sum_range(3, 3), -5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn boundaries() {
    let a = NumArray::new(vec![7]);
    assert_eq!(a.sum_range(0, 0), 7);
    let b = NumArray::new(vec![10, -10, 0]);
    assert_eq!(b.sum_range(0, 2), 0);
    assert_eq!(b.sum_range(1, 2), -10);
}
