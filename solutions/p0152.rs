// 152. Maximum Product Subarray
// Idea: Track both product extremes ending here because a negative factor exchanges their roles.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i32 {
        let (mut low, mut high, mut best) = (nums[0], nums[0], nums[0]);
        for &value in &nums[1..] {
            if value < 0 {
                std::mem::swap(&mut low, &mut high);
            }
            low = value.min(low * value);
            high = value.max(high * value);
            best = best.max(high);
        }
        best
    }
}
