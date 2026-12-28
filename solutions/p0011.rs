// 11. Container With Most Water
// Idea: Moving the shorter side is the only way a narrower container can improve the area.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        let (mut left, mut right) = (0, height.len() - 1);
        let mut best = 0;
        while left < right {
            let area = height[left].min(height[right]) * (right - left) as i32;
            best = best.max(area);
            if height[left] < height[right] {
                left += 1;
            } else {
                right -= 1;
            }
        }
        best
    }
}
