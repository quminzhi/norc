// 35. Search Insert Position (Easy)
// https://leetcode.com/problems/search-insert-position/
//
// A strictly increasing array contains 1 to 10,000 integers. Return the zero-based index of
// target if present. Otherwise return the insertion index that keeps the array sorted,
// possibly one past its end. Use O(log n) time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0035.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0035")]
fn present_at_boundary_or_inside() {
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 5), 2);
    assert_eq!(Solution::search_insert(vec![-5, 0, 1], -5), 0);
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 6), 3);
    assert_eq!(Solution::search_insert(vec![2], 2), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0035")]
fn insert_before_between_or_after() {
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 2), 1);
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 7), 4);
    assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 0), 0);
    assert_eq!(Solution::search_insert(vec![-3, -1, 1], -2), 1);
    assert_eq!(Solution::search_insert(vec![2], 3), 1);
}
