// 223. Rectangle Area (Medium)
// https://leetcode.com/problems/rectangle-area/
//
// Two axis-aligned rectangles are given by their lower-left and upper-right corners. Return
// the area covered by at least one of them. Coordinates range from -10,000 to 10,000, and a
// rectangle may have zero area.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    #[allow(clippy::too_many_arguments)]
    pub fn compute_area(
        ax1: i32,
        ay1: i32,
        ax2: i32,
        ay2: i32,
        bx1: i32,
        by1: i32,
        bx2: i32,
        by2: i32,
    ) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0223.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn overlap_and_containment() {
    assert_eq!(Solution::compute_area(-3, 0, 3, 4, 0, -1, 9, 2), 45);
    assert_eq!(Solution::compute_area(-2, -2, 2, 2, -2, -2, 2, 2), 16);
    assert_eq!(Solution::compute_area(0, 0, 10, 10, 1, 1, 2, 2), 100);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn no_shared_area() {
    assert_eq!(Solution::compute_area(0, 0, 2, 2, 2, 1, 4, 3), 8);
    assert_eq!(Solution::compute_area(-4, -2, -2, 0, 0, 1, 1, 4), 7);
    assert_eq!(Solution::compute_area(0, 0, 0, 5, 0, 0, 2, 3), 6);
}
