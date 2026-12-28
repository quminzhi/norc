// 223. Rectangle Area
// Idea: Add the two rectangle areas and subtract their intersection. Clamp negative
// intersection lengths to zero.
// Time: O(1). Space: O(1).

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
        let width = (ax2.min(bx2) - ax1.max(bx1)).max(0);
        let height = (ay2.min(by2) - ay1.max(by1)).max(0);
        (ax2 - ax1) * (ay2 - ay1) + (bx2 - bx1) * (by2 - by1) - width * height
    }
}
