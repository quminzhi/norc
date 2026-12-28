// 11. Container With Most Water (Medium)
// https://leetcode.com/problems/container-with-most-water/
//
// At each integer position i a vertical segment runs from 0 to height[i]. Select two segments
// as the sides of a container with a horizontal water surface. Return the largest area it can
// hold without tilting. There are 2 to 100,000 heights, each in 0..=10,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0011.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn width_and_limiting_height() {
    assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
    assert_eq!(Solution::max_area(vec![1, 2, 4, 3]), 4);
    assert_eq!(Solution::max_area(vec![1, 9, 9, 1]), 9);
    assert_eq!(Solution::max_area(vec![5, 1, 1, 5]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn short_or_flat() {
    assert_eq!(Solution::max_area(vec![1, 1]), 1);
    assert_eq!(Solution::max_area(vec![0, 9]), 0);
    assert_eq!(Solution::max_area(vec![0, 0, 0]), 0);
    assert_eq!(Solution::max_area(vec![7, 7, 7, 7]), 21);
}
